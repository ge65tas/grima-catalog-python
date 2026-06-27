use grima_catalog::BinCatReader;
use pyo3::exceptions::PyException;
use pyo3::prelude::*;

#[pyclass]
struct CatReader {
    inner: BinCatReader,
}

#[pymethods]
impl CatReader {
    #[new]
    fn new(file_path: String) -> PyResult<Self> {
        Ok(Self {
            inner: BinCatReader::new(file_path).map_err(|e| PyException::new_err(e.to_string()))?,
        })
    }

    fn read_rectangle(
        &mut self,
        ra_center: f64,
        dec_center: f64,
        width: f64,
        height: f64,
    ) -> Vec<[f64; 3]> {
        self.inner.read_rectangle(ra_center, dec_center, width, height)
    }

    fn read_circle(&mut self, ra_center: f64, dec_center: f64, radius: f64) -> Vec<[f64; 3]> {
        self.inner.read_circle(ra_center, dec_center, radius)
    }

}

#[pymodule]
mod grima_catalog_python {
    #[pymodule_export]
    use super::CatReader;
}
