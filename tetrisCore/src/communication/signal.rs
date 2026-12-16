use std::collections::HashMap;

pub struct Signal<T = ()>
{
    listeners: HashMap<usize, Box<dyn FnMut(&T)>>,
    nextId: usize
}

impl<T> Signal<T>
{
    pub fn new() -> Self
    {
        Self
        {
            listeners: HashMap::new(),
            nextId: 0
        }
    }

    pub fn connect<F: FnMut(&T) + 'static>(&mut self, callback: F) -> usize
    {
        let id = self.nextId;
        self.nextId += 1;
        self.listeners.insert(id, Box::new(callback));

        id
    }

    pub fn disconnect(&mut self, id: usize)
    {
        self.listeners.remove(&id);
    }

    pub fn emit(&mut self, args: T)
    {
        for callback in self.listeners.values_mut()
        {
            callback(&args);
        }
    }
}