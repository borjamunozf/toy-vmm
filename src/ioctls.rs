

/// Linux Kernel KVM ioctls
/// https://github.com/AMDESE/linux-kvm/blob/861c0981648f5b64c86fd028ee622096eb7af05a/include/uapi/linux/kvm.h#L886
/// The KVM API are a bunch of ioctls. The actual codes are generated with a macro 
/// Example:
/// #define KVM_CREATE_VM             _IO(KVMIO,   0x01) /* returns a VM fd */
/// _IO macros https://github.com/AMDESE/linux-kvm/blob/861c0981648f5b64c86fd028ee622096eb7af05a/include/uapi/asm-generic/ioctl.h
/// #define _IO(type,nr)		_IOC(_IOC_NONE,(type),(nr),0)
/// #define _IOC(dir,type,nr,size) \
///	(((dir)  << _IOC_DIRSHIFT) | \
///	 ((type) << _IOC_TYPESHIFT) | \
///	 ((nr)   << _IOC_NRSHIFT) | \
///	 ((size) << _IOC_SIZESHIFT))
///
///#ifndef __KERNEL__
///#define _IOC_TYPECHECK(t) (sizeof(t))
///#endif



/// The other values are claculated as follows
/// #define _IOC_NRBITS        8
/// #define _IOC_TYPEBITS        8
/// #define _IOC_NRSHIFT        0
/// #define _IOC_TYPESHIFT        (_IOC_NRSHIFT+_IOC_NRBITS)
/// #define _IOC_SIZESHIFT        (_IOC_TYPESHIFT+_IOC_TYPEBITS)
/// #define _IOC_DIRSHIFT        (_IOC_SIZESHIFT+_IOC_SIZEBITS)
/// 
///


const _IOC_SIZEBITS: u64 = 14;
const _IOC_NRBITS: u64 = 8;
const _IOC_TYPEBITS: u64 = 8;
pub const _IOC_NONE: u64 = 0x00;
pub const _IOC_WRITE: u64 = 0x1;
pub const _IOC_NRSHIFT: u64 = 0;
pub const _IOC_TYPESHIFT: u64 = _IOC_NRSHIFT+_IOC_NRBITS;
pub const _IOC_SIZESHIFT: u64 = _IOC_TYPESHIFT + _IOC_TYPEBITS;
pub const _IOC_DIRSHIFT: u64 = _IOC_SIZESHIFT + _IOC_SIZEBITS;

// Define macros mimicking the KVM C one from ioctl

#[macro_export]
macro_rules! _IOC {
    ($dir:expr, $typ:expr, $nr:expr, $size:expr) => {
        (($dir <<  _IOC_DIRSHIFT) |  ($typ << _IOC_TYPESHIFT) | ($nr << _IOC_NRSHIFT) | ($size << _IOC_SIZESHIFT))
    };
}

#[macro_export]
macro_rules! IO {
    ($typ:expr, $nr:expr) => {
        _IOC!(_IOC_NONE, $typ, $nr, 0)
    };
}

#[macro_export]
macro_rules! _IOW {
   ($typ:expr, $nr:expr, $size_type:ty) => {
        _IOC!(_IOC_WRITE, $typ, $nr, core::mem::size_of::<$size_type>() as u64)
    };
}


pub(crate) use IO;
pub(crate) use _IOC;
pub(crate) use _IOW;
