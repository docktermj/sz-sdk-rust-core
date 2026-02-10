use sz_sdk::{SzDiagnostic, SzError};

pub struct SzDiagnosticCore {}

impl SzDiagnostic for SzDiagnosticCore {
    fn check_repository_performance(&self, _seconds_to_run: i32) -> Result<String, SzError> {
        todo!()
    }

    fn destroy(&mut self) -> Result<(), SzError> {
        todo!()
    }

    fn get_feature(&self, _feature_id: i64) -> Result<String, SzError> {
        todo!()
    }

    fn get_repository_info(&self) -> Result<String, SzError> {
        todo!()
    }

    fn purge_repository(&mut self) -> Result<(), SzError> {
        todo!()
    }
}
