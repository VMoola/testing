/// Declare the DRM ioctls for a driver.
///
/// Each entry in the list should have the form:
///
/// `(ioctl_number, argument_type, flags, user_callback),`
///
/// `argument_type` is the type name within the `bindings` crate.
/// `user_callback` should have the following prototype:
///
/// ```ignore
/// fn foo(device: &kernel::drm::Device<Self, kernel::drm::Registered>,
///        reg_data: &Self::RegistrationData<'_>,
///        data: &mut uapi::argument_type,
///        file: &kernel::drm::File<Self::File>,
/// ) -> Result<u32>
/// ```
/// where `Self` is the drm::drv::Driver implementation these ioctls are being declared within.
///
/// # Examples
///
/// ```ignore
/// kernel::declare_drm_ioctls! {
///     (FOO_GET_PARAM, drm_foo_get_param, ioctl::RENDER_ALLOW, my_get_param_handler),
/// }
/// ```
///
#[macro_export]
macro_rules! declare_drm_ioctls {
    ( $(($cmd:ident, $struct:ident, $flags:expr, $func:expr)),* $(,)? ) => {
        const IOCTLS: &'static [::kernel::drm::ioctl::DrmIoctlDescriptor] = {
            const _:() = {
                let i: u32 = ::kernel::uapi::DRM_COMMAND_BASE;
                // Assert that all the IOCTLs are in the right order and there are no gaps,
                // and that the size of the specified type is correct.
                $(
                    let cmd: u32 = ::kernel::macros::concat_idents!(DRM_IOCTL_, $cmd);
                    ::core::assert!(i == ::kernel::ioctl::_IOC_NR(cmd));
                    ::core::assert!(core::mem::size_of::<$struct>() ==
                                    ::kernel::ioctl::_IOC_SIZE(cmd));
                    #[allow(unused)]
                    let i: u32 = i + 1;
                )*
            };

            let ioctls = &[$(
                ::kernel::drm::ioctl::internal::drm_ioctl_desc {
                    cmd: ::kernel::macros::concat_idents!(DRM_IOCTL_, $cmd) as u32,
                    func: {
                        #[allow(non_snake_case)]
                        unsafe extern "C" fn $cmd(
                                raw_dev: *mut ::kernel::drm::ioctl::internal::drm_device,
                                raw_data: *mut ::core::ffi::c_void,
                                raw_file: *mut ::kernel::drm::ioctl::internal::drm_file,
                        ) -> core::ffi::c_int {
                            // SAFETY:
                            // - The DRM core ensures the device lives while callbacks are being
                            //   called.
                            // - The DRM device must have been registered when we're called through
                            //   an IOCTL.
                            //
                            // INVARIANT: The `Ioctl` context requires that the device has been
                            // registered via `drm_dev_register()` at some point; the DRM core
                            // guarantees this for ioctl dispatch callbacks.
                            //
                            // FIXME: Currently there is nothing enforcing that the types of the
                            // dev/file match the current driver these ioctls are being declared
                            // for, and it's not clear how to enforce this within the type system.
                            let dev: &::kernel::drm::device::Device<_, ::kernel::drm::Ioctl> =
                                unsafe { ::kernel::drm::device::Device::from_raw(raw_dev) };

                            // Type-inference anchor: the closure is never called but ties `dev`'s
                            // type to `$func`'s first parameter, which the compiler cannot infer
                            // through method resolution and associated-type projections alone.
                            #[allow(unreachable_code)]
                            let _ = || {
                                let __ptr = ::kernel::drm::ioctl::internal::__dev_ctx_cast(
                                    ::core::ptr::from_ref(dev),
                                );

                                $func(
                                    // SAFETY: This closure is never executed; the dereference
                                    // exists purely to unify the type parameter with `$func`.
                                    // The pointer is valid regardless.
                                    unsafe { &*__ptr },
                                    unreachable!(),
                                    unreachable!(),
                                    unreachable!(),
                                )
                            };

                            // Enforce that the handler accepts higher-ranked
                            // lifetimes, preventing it from requiring 'static
                            // references that could escape this scope.
                            let _: for<'a> fn(&'a _, &'a _, &'a mut _, &'a _) -> _ = $func;

                            let Some(guard) = dev.registration_guard() else {
                                return ::kernel::error::code::ENODEV.to_errno();
                            };

                            // SAFETY: The ioctl argument has size `_IOC_SIZE(cmd)`, which we
                            // asserted above matches the size of this type, and all bit patterns of
                            // UAPI structs must be valid.
                            // The `ioctl` argument is exclusively owned by the handler
                            // and guaranteed by the C implementation (`drm_ioctl()`) to remain
                            // valid for the entire lifetime of the reference taken here.
                            // There is no concurrent access or aliasing; no other references
                            // to this object exist during this call.
                            let data = unsafe { &mut *(raw_data.cast::<$struct>()) };
                            // SAFETY: This is just the DRM file structure
                            let file = unsafe { ::kernel::drm::File::from_raw(raw_file) };

                            match guard.registration_data_with(|reg_data| {
                                $func(&*guard, reg_data, data, file)
                            }) {
                                Err(e) => e.to_errno(),
                                Ok(i) => i.try_into()
                                            .unwrap_or(::kernel::error::code::ERANGE.to_errno()),
                            }
                        }
                        Some($cmd)
                    },
                    flags: $flags,
                    name: ::kernel::str::as_char_ptr_in_const_context(
                        ::kernel::c_str!(::core::stringify!($cmd)),
                    ),
                }
            ),*];
            ioctls
        };
    };
}
