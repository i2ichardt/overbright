//! VR through OpenXR (opt-in: the Cargo feature `vr` and the game's `--vr`; VR_PLAN.md). Not the original: without
//! both, nothing here runs and the game opens its device as before ([`Gpu::ahead`]).
//!
//! Phase 1 (bring-up): the game's Vulkan instance and device are made *through* the OpenXR runtime
//! (`XR_KHR_vulkan_enable2`: `xrCreateVulkanInstanceKHR` / `xrCreateVulkanDeviceKHR`, on the GPU the runtime
//! names), then wrapped into wgpu through wgpu-hal's raw-handle entry points (`Instance::from_raw`,
//! `Adapter::device_from_raw`, `wgpu::Instance::from_hal`, `create_adapter_from_hal`, `create_device_from_hal`), so
//! the window, the renderer and a later headset swapchain all share one device. A session on that device runs its
//! frame loop on a thread of its own (`xr frames`) and submits empty frames: the headset shows the runtime's own
//! surroundings, not a frozen picture. The game's simulation and drawing never wait on the headset.
//!
//! Any failure (no runtime, no headset, a refused extension or device) is one log line and the flat game.

use std::ffi::{CStr, c_char};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use anyhow::{Context, Result, anyhow, bail};
use ash::vk::{self, Handle};
use openxr as xr;
use wgpu::hal;
use wgpu::hal::api::Vulkan;

use crate::render::core::gpu::Gpu;

/// The Vulkan version asked for: wgpu-hal 30 uses up to 1.3, and the runtime may allow less.
const VK_TARGET: (u32, u32) = (1, 3);

static REQUESTED: AtomicBool = AtomicBool::new(false);

/// The headset's session and its frame thread, alive until the process ends once made.
static RUNNING: OnceLock<Running> = OnceLock::new();

/// `--vr`: make the game's device through OpenXR (before the device is opened, `shell::start_ahead`).
pub fn request() {
    REQUESTED.store(true, Ordering::Relaxed);
}

/// Whether `--vr` was given.
pub fn requested() -> bool {
    REQUESTED.load(Ordering::Relaxed)
}

/// Whether a headset session was made (the frame thread runs).
pub fn active() -> bool {
    RUNNING.get().is_some()
}

struct Running {
    _session: xr::Session<xr::Vulkan>,
    _thread: std::thread::JoinHandle<()>,
}

/// The game's [`Gpu`] made through the OpenXR runtime, with the headset's session started on it; its wgpu
/// instance is the one the window's surface is made from. Nothing is published yet ([`Gpu::publish`]).
pub(crate) fn open() -> Result<(wgpu::Instance, Gpu)> {
    let _t = ob_core::prof::span("xr open");
    // The OpenXR loader is linked in (the `static` feature): it finds the active runtime from the registry
    // (Meta's or SteamVR's, whichever was set active).
    let entry = xr::Entry::linked(&()).context("OpenXR loader")?;
    let available = entry.enumerate_extensions().context("OpenXR: listing the runtime's extensions")?;
    if !available.khr_vulkan_enable2 {
        bail!("the OpenXR runtime does not offer XR_KHR_vulkan_enable2 (Vulkan)");
    }
    let mut wanted = xr::ExtensionSet::default();
    wanted.khr_vulkan_enable2 = true;
    let version = ob_core::build_info::version_line();
    let instance = entry
        .create_instance(
            &xr::ApplicationInfo {
                application_name: "Overbright",
                application_version: 0,
                engine_name: "Overbright",
                engine_version: 0,
                api_version: xr::Version::new(1, 0, 0),
            },
            &wanted,
            &[],
            &(),
        )
        .context("OpenXR: no runtime (is one set active, Meta Quest Link or SteamVR?)")?;
    let props = instance.properties().context("OpenXR: runtime properties")?;
    log::info!(
        "VR: OpenXR runtime {} {}.{}.{} ({version})",
        props.runtime_name,
        props.runtime_version.major(),
        props.runtime_version.minor(),
        props.runtime_version.patch()
    );
    let system = instance
        .system(xr::FormFactor::HEAD_MOUNTED_DISPLAY)
        .context("OpenXR: no headset found (is it connected and awake?)")?;
    if let Ok(sp) = instance.system_properties(system) {
        log::info!(
            "VR: headset {} (vendor {:#x}), up to {}x{} per eye",
            sp.system_name,
            sp.vendor_id,
            sp.graphics_properties.max_swapchain_image_width,
            sp.graphics_properties.max_swapchain_image_height
        );
    }
    if let Ok(views) = instance.enumerate_view_configuration_views(system, xr::ViewConfigurationType::PRIMARY_STEREO) {
        for (i, v) in views.iter().enumerate() {
            log::info!(
                "VR: eye {i}: recommended {}x{}, {} samples",
                v.recommended_image_rect_width,
                v.recommended_image_rect_height,
                v.recommended_swapchain_sample_count
            );
        }
    }

    let reqs = instance.graphics_requirements::<xr::Vulkan>(system).context("OpenXR: Vulkan requirements")?;
    let target = xr::Version::new(VK_TARGET.0 as u16, VK_TARGET.1 as u16, 0);
    if target < reqs.min_api_version_supported {
        bail!("the OpenXR runtime needs Vulkan {}.{} or newer", reqs.min_api_version_supported.major(), reqs.min_api_version_supported.minor());
    }
    let target = target.min(reqs.max_api_version_supported);
    let vk_version = vk::make_api_version(0, target.major() as u32, target.minor() as u32, 0);

    // SAFETY: the Vulkan loader of the system, as wgpu-hal loads it.
    let vk_entry = unsafe { ash::Entry::load() }.context("Vulkan loader")?;
    let flags = wgpu::InstanceFlags::default().with_env();
    let inst_exts = hal::vulkan::Instance::desired_extensions(&vk_entry, vk_version, flags)
        .map_err(|e| anyhow!("Vulkan instance extensions: {e}"))?;
    let inst_ext_ptrs: Vec<*const c_char> = inst_exts.iter().map(|e| e.as_ptr()).collect();
    let app_name = c"Overbright";
    let app_info = vk::ApplicationInfo::default()
        .application_name(app_name)
        .engine_name(app_name)
        .api_version(vk_version);
    let create_info = vk::InstanceCreateInfo::default().application_info(&app_info).enabled_extension_names(&inst_ext_ptrs);
    // SAFETY: the create info and the strings it points at outlive the call; the runtime adds what it needs.
    let raw_instance = unsafe {
        instance.create_vulkan_instance(
            system,
            std::mem::transmute::<vk::PFN_vkGetInstanceProcAddr, xr::sys::platform::VkGetInstanceProcAddr>(
                vk_entry.static_fn().get_instance_proc_addr,
            ),
            &create_info as *const _ as *const _,
        )
    }
    .context("OpenXR: making the Vulkan instance")?
    .map_err(|r| anyhow!("OpenXR: the Vulkan instance was refused ({:?})", vk::Result::from_raw(r)))?;
    let raw_instance = vk::Instance::from_raw(raw_instance as u64);
    // SAFETY: made just now from `vk_entry`.
    let ash_instance = unsafe { ash::Instance::load(vk_entry.static_fn(), raw_instance) };
    // SAFETY: the instance made above.
    let phd = unsafe { instance.vulkan_graphics_device(system, raw_instance.as_raw() as _) }
        .context("OpenXR: the headset's GPU")?;
    let phd = vk::PhysicalDevice::from_raw(phd as u64);

    // SAFETY: `raw_instance` was made from `vk_entry` with `inst_exts` at `vk_version` and wgpu's flags. It is
    // never destroyed (the drop callback): the runtime's session holds it until the process ends.
    let hal_instance = unsafe {
        hal::vulkan::Instance::from_raw(
            vk_entry.clone(),
            ash_instance.clone(),
            vk_version,
            0,
            None,
            inst_exts,
            flags,
            Default::default(),
            false,
            Some(Box::new(|| ())),
        )
    }
    .map_err(|e| anyhow!("wgpu: the Vulkan instance: {e}"))?;
    let exposed = hal_instance.expose_adapter(phd).context("wgpu: the headset's GPU is not usable")?;
    // SAFETY: wgpu takes the hal instance over; the adapter is from it.
    let wgpu_instance = unsafe { wgpu::Instance::from_hal::<Vulkan>(hal_instance) };
    let adapter = unsafe { wgpu_instance.create_adapter_from_hal(exposed) };
    let info = adapter.get_info();
    log::info!("VR: GPU {} ({:?}, driver {} {})", info.name, info.backend, info.driver, info.driver_info);

    // The same features the flat game asks for (no Ray Traced tier in VR).
    let features = Gpu::device_features(&adapter);
    let limits = adapter.limits();
    let memory_hints = crate::render::core::gpu::memory_hints();
    let family_index = graphics_family(&ash_instance, phd).context("Vulkan: the GPU has no graphics queue")?;
    // SAFETY: the adapter is a Vulkan one (made above).
    let hal_adapter = unsafe { adapter.as_hal::<Vulkan>() }.context("wgpu: not a Vulkan adapter")?;
    let dev_exts = hal_adapter.required_device_extensions(features);
    let dev_ext_ptrs: Vec<*const c_char> = dev_exts.iter().map(|e: &&CStr| e.as_ptr()).collect();
    let mut phd_features = hal_adapter.physical_device_features(&dev_exts, features);
    let priorities = [1.0f32];
    let queue_info = [vk::DeviceQueueCreateInfo::default().queue_family_index(family_index).queue_priorities(&priorities)];
    let dev_info = vk::DeviceCreateInfo::default().queue_create_infos(&queue_info).enabled_extension_names(&dev_ext_ptrs);
    let dev_info = phd_features.add_to_device_create(dev_info);
    // SAFETY: the create info and what it points at outlive the call.
    let raw_device = unsafe {
        instance.create_vulkan_device(
            system,
            std::mem::transmute::<vk::PFN_vkGetInstanceProcAddr, xr::sys::platform::VkGetInstanceProcAddr>(
                vk_entry.static_fn().get_instance_proc_addr,
            ),
            phd.as_raw() as _,
            &dev_info as *const _ as *const _,
        )
    }
    .context("OpenXR: making the Vulkan device")?
    .map_err(|r| anyhow!("OpenXR: the Vulkan device was refused ({:?})", vk::Result::from_raw(r)))?;
    let raw_device = vk::Device::from_raw(raw_device as u64);
    // SAFETY: made just now on `phd` of `ash_instance`.
    let ash_device = unsafe { ash::Device::load(ash_instance.fp_v1_0(), raw_device) };
    // SAFETY: made from this adapter with `family_index`, `dev_exts` and the adapter's own physical-device
    // features for `features`. Never destroyed by wgpu (the drop callback): the session uses it until the end.
    let open = unsafe {
        hal_adapter.device_from_raw(
            ash_device,
            Some(Box::new(|| ())),
            &dev_exts,
            features,
            &limits,
            &memory_hints,
            family_index,
            0,
        )
    }
    .map_err(|e| anyhow!("wgpu: the Vulkan device: {e}"))?;
    drop(hal_adapter);
    // SAFETY: `open` was made from this adapter with exactly `features`.
    let (device, queue) = unsafe {
        adapter.create_device_from_hal::<Vulkan>(
            open,
            &wgpu::DeviceDescriptor {
                label: Some("nfsu2 (VR)"),
                required_features: features,
                required_limits: limits,
                memory_hints,
                ..Default::default()
            },
        )
    }
    .context("wgpu: the VR device")?;

    // SAFETY: the handles are the ones the runtime made above, alive for the process.
    let (session, waiter, stream) = unsafe {
        instance.create_session::<xr::Vulkan>(
            system,
            &xr::vulkan::SessionCreateInfo {
                instance: raw_instance.as_raw() as _,
                physical_device: phd.as_raw() as _,
                device: raw_device.as_raw() as _,
                queue_family_index: family_index,
                queue_index: 0,
            },
        )
    }
    .context("OpenXR: the session")?;
    let space = session
        .create_reference_space(xr::ReferenceSpaceType::LOCAL, xr::Posef::IDENTITY)
        .context("OpenXR: the reference space")?;
    log::info!("VR: session made (Vulkan {}.{}, queue family {family_index}); waiting for the headset", target.major(), target.minor());
    let thread = {
        let (instance, session) = (instance.clone(), session.clone());
        std::thread::Builder::new()
            .name("xr frames".into())
            .spawn(move || frame_loop(instance, session, waiter, stream, space))
            .context("the VR frame thread")?
    };
    let _ = RUNNING.set(Running { _session: session, _thread: thread });
    Ok((wgpu_instance.clone(), Gpu::assemble(wgpu_instance, adapter, device, queue)))
}

/// The first queue family that draws (the game's one queue).
fn graphics_family(instance: &ash::Instance, phd: vk::PhysicalDevice) -> Option<u32> {
    // SAFETY: `phd` is of `instance`.
    let families = unsafe { instance.get_physical_device_queue_family_properties(phd) };
    families.iter().position(|f| f.queue_flags.contains(vk::QueueFlags::GRAPHICS)).map(|i| i as u32)
}

/// The session's events and frames: begun when the runtime says ready, empty frames while it runs (no layers:
/// the runtime shows its own surroundings), ended when it stops; the thread ends with the session.
fn frame_loop(
    instance: xr::Instance,
    session: xr::Session<xr::Vulkan>,
    mut waiter: xr::FrameWaiter,
    mut stream: xr::FrameStream<xr::Vulkan>,
    _space: xr::Space,
) {
    let mut events = xr::EventDataBuffer::new();
    let mut running = false;
    let mut frames: u64 = 0;
    loop {
        while let Some(event) = match instance.poll_event(&mut events) {
            Ok(e) => e,
            Err(e) => {
                log::warn!("VR: events: {e}");
                return;
            }
        } {
            match event {
                xr::Event::SessionStateChanged(s) => {
                    let state = s.state();
                    log::info!("VR: session {state:?}");
                    match state {
                        xr::SessionState::READY => match session.begin(xr::ViewConfigurationType::PRIMARY_STEREO) {
                            Ok(_) => running = true,
                            Err(e) => log::warn!("VR: begin: {e}"),
                        },
                        xr::SessionState::STOPPING => {
                            running = false;
                            if let Err(e) = session.end() {
                                log::warn!("VR: end: {e}");
                            }
                        }
                        xr::SessionState::EXITING | xr::SessionState::LOSS_PENDING => {
                            log::info!("VR: session over after {frames} frames; the flat game goes on");
                            return;
                        }
                        _ => {}
                    }
                }
                xr::Event::InstanceLossPending(_) => {
                    log::warn!("VR: the runtime is going away; the flat game goes on");
                    return;
                }
                xr::Event::EventsLost(e) => log::warn!("VR: {} events lost", e.lost_event_count()),
                _ => {}
            }
        }
        if !running {
            std::thread::sleep(std::time::Duration::from_millis(50));
            continue;
        }
        // Paced by the runtime (wait_frame blocks until the next display time), on this thread only.
        let state = match waiter.wait() {
            Ok(s) => s,
            Err(e) => {
                log::warn!("VR: wait_frame: {e}");
                continue;
            }
        };
        if let Err(e) = stream.begin() {
            log::warn!("VR: begin_frame: {e}");
            continue;
        }
        if let Err(e) = stream.end(state.predicted_display_time, xr::EnvironmentBlendMode::OPAQUE, &[]) {
            log::warn!("VR: end_frame: {e}");
            continue;
        }
        frames += 1;
        if frames == 1 || frames % 3600 == 0 {
            log::info!(
                "VR: {frames} frames submitted (every {:.2} ms)",
                state.predicted_display_period.as_nanos() as f64 / 1e6
            );
        }
    }
}
