use crate::kvm::KVM;




pub mod kvm;
mod ioctls;

struct VirtualMachineManager {}

impl VirtualMachineManager {
    fn create(&self) {

    }

    fn delete(&self) {

    }
}

fn main() {
   
    let kvm = KVM::new();
    println!("kvm: {:#?}", kvm);
    match kvm.create_vm() {
        Ok(vm) => {
            println!("vm: {:#?}", vm);
        },
        Err(e) => {
            eprintln!("error: {:#?}", e)
        }
    }

}
