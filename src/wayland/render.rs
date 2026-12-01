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

pub fn render<State>(
    shm: &WlShm,
    surface: &WlSurface,
    width: u32,
    height: u32,
    qh: &QueueHandle<State>,
) where
    State: Dispatch<WlShmPool, ()> + Dispatch<WlBuffer, ()> + 'static,
{
    draw_solid_color(shm, surface, width, height, 0x00808080, qh);
}

fn draw_solid_color<State>(
    shm: &WlShm,
    surface: &WlSurface,
    width: u32,
    height: u32,
    color_xrgb: u32,
    qh: &QueueHandle<State>,
) where
    State: Dispatch<WlShmPool, ()> + Dispatch<WlBuffer, ()> + 'static,
{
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
        pixels.fill(color_xrgb);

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

    pool.destroy();
}
