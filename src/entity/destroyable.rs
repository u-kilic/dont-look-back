// It is assumed that at the end of a tick any is_destroyed() object will be taken out of any iteration lists so that no more interaction happens
pub trait Destroyable {
    fn is_destroyed(&self) -> bool;
    fn set_destroy(&mut self, b: bool);
    fn on_destroy(&self);

    fn destroy(&mut self) {
        self.set_destroy(true);
        self.on_destroy();
    }
}

#[allow(dead_code)]
pub fn remove_all_destroyed(v: &mut Vec<impl Destroyable>) {
    v.retain(|x| !x.is_destroyed());
}

#[allow(dead_code)]
pub fn remove_all_destroyed_dyn(v: &mut Vec<Box<dyn Destroyable>>) {
    v.retain(|x| !x.is_destroyed());
}
