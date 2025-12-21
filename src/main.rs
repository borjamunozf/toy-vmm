use std::{error::Error, fmt::Display, os::fd::AsRawFd};

use crate::kvm::{KVM, KvmRegisters, KvmUserspaceMemoryRegion};

mod ioctls;
pub mod kvm;

struct VirtualMachineManager {}

impl VirtualMachineManager {
    fn create(&self) {}

    fn delete(&self) {}
}

#[derive(Debug)]
struct GuestMemoryError {
    mem_size: usize,
    guest_addr: u64,
    in_data_length: usize,
}

impl Display for GuestMemoryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        return write!(
            f,
            "virtual machine guest memsize is {}, but overflow occurs with addr {} and input length {}",
            self.mem_size, self.guest_addr, self.in_data_length
        );
    }
}

impl Error for GuestMemoryError {}

fn write_guest_bytes(
    host_ptr: *mut u8,
    mem_size: usize,
    guest_addr: u64,
    data: &[u8],
) -> Result<(), GuestMemoryError> {
    if (guest_addr as usize)
        .checked_add(data.len())
        .map_or(true, |end| end > mem_size)
    {
        return Err(GuestMemoryError {
            mem_size: mem_size,
            guest_addr: guest_addr,
            in_data_length: data.len(),
        });
    }

    unsafe {
        std::ptr::copy_nonoverlapping(data.as_ptr(), host_ptr.add(guest_addr as usize), data.len());
    }

    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let kvm = KVM::new();
    let max_vpcus = kvm.get_max_vcpus().unwrap();
    println!("max vcpus: {}", max_vpcus);
    let rc_vcpus = kvm.get_recommended_vcpus().unwrap();
    println!("rc_vcpus: {}", rc_vcpus);

    //Allocate host memory region with 256Mb
    let mem_size = 256 * 1024 * 1024;
    let host_mem = unsafe {
        libc::mmap(
            std::ptr::null_mut(),
            mem_size,
            libc::PROT_READ | libc::PROT_WRITE,
            libc::MAP_PRIVATE | libc::MAP_ANONYMOUS,
            -1,
            0,
        )
    };

    let mut vm = kvm.create_vm()?;
    vm.set_memory_region(&KvmUserspaceMemoryRegion {
        slot: 0,
        flags: 0,
        guest_phys_addr: 0,
        memory_size: mem_size as u64,
        userspace_addr: host_mem as u64,
    })?;

    //Write HLT to VM guest memory.
    let htl: &[u8] = &[0xF4];
    assert!(write_guest_bytes(host_mem as *mut u8, mem_size, 0, htl).is_err());

    //Create vcpu

    vm.create_vcpus(1)?;
    
    let vcpu_mem_size = kvm.get_vcpu_mem_size();

    //Allocate mmap for vcpu
    let vpcu_run = unsafe {
        libc::mmap(
            std::ptr::null_mut(),
            vcpu_mem_size,
            libc::PROT_READ | libc::PROT_WRITE,
            libc::MAP_PRIVATE | libc::MAP_ANONYMOUS,
            vm.vcpus[0].fd.as_raw_fd(),
            0
        )
    };

    
    //Set reg to start 
    let kvm_regs = KvmRegisters{
        rip: 0,
    };

    vm.vcpus[0].set_registers(kvm_regs);
    //Run vcpu


    Ok(())
}

#[test]
fn test_hlt_guest_memory() {
    let kvm = KVM::new();
    //Allocate host memory region with 256Mb
    let mem_size = 256 * 1024 * 1024;
    let host_mem = unsafe {
        libc::mmap(
            std::ptr::null_mut(),
            mem_size,
            libc::PROT_READ | libc::PROT_WRITE,
            libc::MAP_PRIVATE | libc::MAP_ANONYMOUS,
            -1,
            0,
        )
    };

    let vm = kvm.create_vm().unwrap();
    vm.set_memory_region(&KvmUserspaceMemoryRegion {
        slot: 0,
        flags: 0,
        guest_phys_addr: 0,
        memory_size: mem_size as u64,
        userspace_addr: host_mem as u64,
    })
    .unwrap();

    //Write HLT to VM guest memory.
    let htl: &[u8] = &[0xF4];
    assert!(write_guest_bytes(host_mem as *mut u8, mem_size, 0, htl).is_err())



}
