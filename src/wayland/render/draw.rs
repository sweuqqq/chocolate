use std::os::fd::AsFd;

use wayland_client::{
    Dispatch, QueueHandle,
    protocol::{
        wl_buffer::WlBuffer,
        wl_shm::{Format, WlShm},
        wl_shm_pool::WlShmPool,
        wl_surface::WlSurface,
    },
};

use crate::wayland::render::text;

pub fn render<State>(
    shm: &WlShm,
    surface: &WlSurface,
    width: u32,
    height: u32,
    qh: &QueueHandle<State>,
) where
    State: Dispatch<WlShmPool, ()> + Dispatch<WlBuffer, ()> + 'static,
{
    if width == 0 || height == 0 {
        return;
    }

    let stride = width * 4;
    let size = (stride * height) as usize;

    let fd = rustix::fs::memfd_create("waylock-shm", rustix::fs::MemfdFlags::CLOEXEC).unwrap();
    rustix::fs::ftruncate(&fd, size as u64).unwrap();

    unsafe {
        let ptr = rustix::mm::mmap(
            std::ptr::null_mut(),
            size,
            rustix::mm::ProtFlags::READ | rustix::mm::ProtFlags::WRITE,
            rustix::mm::MapFlags::SHARED,
            &fd,
            0,
        )
        .unwrap();

        let pixels = std::slice::from_raw_parts_mut(ptr as *mut u32, (width * height) as usize);

        pixels.fill(0x00000000);

        let scale = 2;
        let w = 600;
        let h = 300;
        let x = width.saturating_sub(w) / 2;
        let y = height.saturating_sub(h) / 2;

        // Title
        let title = "Chocolate";
        text::draw(
            pixels,
            width,
            height,
            x + (w - text::width(title, scale)) / 2,
            y + 24,
            title,
            0x00FFFFFF,
            scale,
        );

        rustix::mm::munmap(ptr, size).unwrap();
    }

    let pool = shm.create_pool(fd.as_fd(), size as i32, qh, ());
    let buffer = pool.create_buffer(
        0,
        width as i32,
        height as i32,
        stride as i32,
        Format::Xrgb8888,
        qh,
        (),
    );

    surface.attach(Some(&buffer), 0, 0);
    surface.damage_buffer(0, 0, width as i32, height as i32);
    surface.commit();

    // pool.destroy();
}
