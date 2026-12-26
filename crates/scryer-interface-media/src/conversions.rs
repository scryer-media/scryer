pub trait FromApplication<T> {
    fn from_application(value: T) -> Self;
}

pub trait IntoApplication<T> {
    fn into_application(self) -> T;
}
