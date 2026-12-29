// Standalone UEFI application used to exercise recovery after StartImage.
#![no_std]
#![no_main]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {
        core::hint::spin_loop()
    }
}
#[no_mangle]
pub extern "efiapi" fn efi_main(_: usize, _: usize) -> usize {
    (1usize << (usize::BITS - 1)) | 21 // EFI_ABORTED
}
