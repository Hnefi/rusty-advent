pub struct TwoDimensionalArray<T> {
    pub data: Vec<T>,
    pub line_length: usize,
}

impl<T> TwoDimensionalArray<T> {
    pub fn new() -> Self {
        TwoDimensionalArray {
            data: Vec::new(),
            line_length: 0,
        }
    }

    pub fn new_from_data(data: Vec<T>, line_length: usize) -> Self {
        TwoDimensionalArray { data, line_length }
    }
}

impl<T> Default for TwoDimensionalArray<T> {
    fn default() -> Self {
        Self::new()
    }
}
