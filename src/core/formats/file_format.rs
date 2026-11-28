pub trait FileFormat {
    fn valid_formats(&self) -> Vec<&str>;

    fn id(&self) -> &str {
        self.valid_formats()
            .first()
            .expect("No main format found for File format!")
    }
}
