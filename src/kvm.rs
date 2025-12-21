use std::{fmt::Error, fs::File, io, ops::Add, os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd}};

use crate::{ioctls::{_IOC, _IOC_DIRSHIFT, _IOC_NONE, _IOC_NRSHIFT, _IOC_SIZESHIFT, _IOC_TYPESHIFT, _IOC_WRITE, _IOW, IO}, kvm};

const KVM_SUBSYSTEM: &'static str = "/dev/kvm";
const KVMIO: u64 = 0xAE;


const KVM_CREATE_VM: u64 = IO!(KVMIO, 0x01);
const KVM_CREATE_VCPU: u64 = IO!(KVMIO, 0x41);
const KVM_RUN: u64 = IO!(KVMIO, 0x80);
const KVM_CHECK_EXTENSION: u64 = IO!(KVMIO, 0x03);

// VCPUs ioctls
const KVM_GET_REGS: u64 = IO!(KVMIO, 0x81);
const KVM_SET_REGS: u64 = _IOW!(KVMIO, 0x82, KvmRegisters);
const KVM_SET_USER_MEMORY_REGION: u64 = _IOW!(KVMIO, 0x46, KvmUserspaceMemoryRegion);
const KVM_GET_VCPU_MMAP_SIZE: u64 = IO!(KVMIO, 0x04);
const KVM_CAP_NR_VCPUS: u64 = 9;
const KVM_CAP_MAX_VCPUS: u64 = 0;
const KVM_CAP_NR_MEMSLOTS: u64 = 10;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct KvmUserspaceMemoryRegion {
    pub slot: u32,
    pub flags: u32,
    pub guest_phys_addr: u64,
    pub memory_size: u64,
    pub userspace_addr: u64
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct KvmRun {
    pub request_interrupt_window: u8, //in
    pub inmmediate_exit: u8, //in
    pub padding1: u8, //in
    pub exit_reason: u32, //out
    pub ready_for_interrupt_injection: u8,
    pub if_flag: u8,
    pub flags: u16,
    pub cr8: u64,
    pub apic_base: u64,
    pub fail_entry: KvmExitFailEntry,
    pub io: KvmExitIO
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct KvmExitFailEntry {
    hardware_entry_failure_reason: u64
}

pub struct KvmExitException {
    exception: u32,
    error_code: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct KvmExitIO {
    direction: u8,
    size: u8,
    port: u16,
    count: u32,
    data_offset: u64
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct KvmRegisters {
    pub rax: u64,
    pub rbx: u64, 
    pub rcs: u64, 
    pub rdx: u64,
    pub rsi: u64,
    pub rdi: u64,
    pub rsp: u64,
    pub rbp: u64,
    pub r8: u64,
    pub r9: u64,
    pub r10: u64,
    pub r11: u64,
    pub r12: u64,
    pub r13: u64,
    pub r14: u64,
    pub r15: u64,
    pub rip: u64,
    pub rflags: u64
}
#[derive(Debug)]
pub struct KVM {
    handle: File
}

#[derive(Debug)]
pub struct VirtualMachine {
    fd: i32,
    pub vcpus: Vec<Vcpu>,
    host_mem: u8,
}

#[derive(Debug)]
pub struct Vcpu {
    pub fd: OwnedFd
}

impl KVM {
    pub fn new() -> KVM {
        let f = File::open(KVM_SUBSYSTEM).expect("Could not open KVM Subsystem /dev/kvm");
        return KVM {
            handle: f
        }
    }

    pub fn create_vm(&self) -> Result<VirtualMachine, std::io::Error> {
        let vm_fd: i32 = unsafe { 
            libc::ioctl(self.handle.as_raw_fd(), KVM_CREATE_VM)
        };

        if vm_fd < 0 {
            return Err(std::io::Error::last_os_error());
        }

        Ok(VirtualMachine { fd: vm_fd, vcpus: Vec::new(), host_mem: 0})
    }


    pub fn get_recommended_vcpus(&self) -> Result<i32, std::io::Error> {
        let rec_vcpus: i32 = unsafe {
            libc::ioctl(self.handle.as_raw_fd(), KVM_CHECK_EXTENSION, KVM_CAP_NR_VCPUS)
        };

        if rec_vcpus == 0 {
            return Err(std::io::Error::last_os_error());
        }

        Ok(rec_vcpus)
    }   


    pub fn get_max_vcpus(&self) -> Result<i32, std::io::Error> {
        let max_cpus: i32 = unsafe {
            libc::ioctl(self.handle.as_raw_fd(), KVM_CHECK_EXTENSION, KVM_CAP_MAX_VCPUS)
        };

        if max_cpus == 0 {
            return Err(std::io::Error::last_os_error())
        }

        Ok(max_cpus)
    }

    pub fn get_vcpu_mem_size(&self) -> usize{
        let vcpu_mem_size: i32= unsafe {
            libc::ioctl(self.handle.as_raw_fd(), KVM_GET_VCPU_MMAP_SIZE)
        };

        return vcpu_mem_size as usize
    }

}


impl VirtualMachine {
    pub fn create_vcpus(&mut self, n_cpus: u32) -> io::Result<()> {
        for vcpu in  0..=n_cpus {
            let vcpu_fd = self.create_vcpu()?;
            self.vcpus.push(Vcpu{fd: unsafe { OwnedFd::from_raw_fd(vcpu_fd) }})
        }
        Ok(())
    }


    fn create_vcpu(&self) -> Result<i32, std::io::Error> {
        let vcpu_fd: i32 = unsafe {
            libc::ioctl(self.fd, KVM_CREATE_VCPU)
        };

        if vcpu_fd <  0 {
            return Err(std::io::Error::last_os_error())
        }

        Ok(vcpu_fd)
    }

    fn run_vcpu(&self, vcpu_fd: i32) -> Result<i32, std::io::Error> {
        let result: i32 = unsafe {
            libc::ioctl(vcpu_fd, KVM_RUN)
        };

        if result < 0 {
            return Err(std::io::Error::last_os_error())
        }
        Ok(result)
    }


    //This ioctl allows the user to create, modify or delete a guest physical memory slot. Bits 0-15 of “slot” specify the slot id and this value should be less than the maximum number of user memory slots supported per VM.
    // The maximum allowed slots can be queried using KVM_CAP_NR_MEMSLOTS. Slots may not overlap in guest physical address space.
    pub fn set_memory_region(&self, memory_region: &KvmUserspaceMemoryRegion) -> io::Result<()> {
        let result: i32 = unsafe {
            libc::ioctl(self.fd, KVM_SET_USER_MEMORY_REGION, memory_region)
        };

        if result <  0 {
            return Err(std::io::Error::last_os_error())
        }

        Ok(())
    }
}

impl Vcpu {

    //fn get_registers(&self) -> io::Result<KvmRegisters> {
    //    let result: i32 = unsafe {
    //       libc::ioctl(self.fd, KVM_GET_REGS)
    //    };
//
    //    if result < 0 {
    //        return Err(io::Error::last_os_error())
    //    }
//
    //    Ok(())
//
//
    //}

    pub fn set_registers(&self, kvm_regs: KvmRegisters) -> io::Result<()> {
        let result: i32 = unsafe {
           libc::ioctl(self.fd.as_raw_fd(), KVM_SET_REGS, kvm_regs)
        };

        if result < 0 {
            return Err(std::io::Error::last_os_error())
        }

        Ok(())
    }

    fn run() {
      
    }
}