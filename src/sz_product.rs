use sz_sdk::{SzError, SzProduct};

pub struct SzProductCore {}

impl SzProduct for SzProductCore {
    fn destroy(&mut self) -> Result<(), SzError> {
        todo!()
    }

    fn get_license(&self) -> Result<String, SzError> {
        todo!()
    }

    fn get_version(&self) -> Result<String, SzError> {
        todo!()
    }
}
