pub trait FileFormat {
    fn valid_formats(&self) -> &'static [&'static str];

    fn id(&self) -> &'static str {
        self.valid_formats()
            .first()
            .expect("No main format found for File format!")
    }
}
