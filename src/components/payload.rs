use crate::utils::units::Mass;

/// Payload management for drones
#[derive(Debug, Clone)]
pub struct Payload {
    /// Maximum payload capacity
    max_capacity: Mass,
    
    /// Current payload weight
    current_weight: Mass,
    
    /// Items in the payload
    items: Vec<PayloadItem>,
}

/// Item in a payload
#[derive(Debug, Clone)]
pub struct PayloadItem {
    /// Name of the item
    name: String,
    
    /// Weight of the item
    weight: Mass,
    
    /// Description
    description: Option<String>,
}

impl Payload {
    /// Create a new Payload with the given capacity
    pub fn new(capacity: Mass) -> Self {
        Self {
            max_capacity: capacity,
            current_weight: Mass::new(0.0),
            items: Vec::new(),
        }
    }
    
    /// Add an item to the payload
    pub fn add_item(&mut self, item: PayloadItem) -> Result<(), &'static str> {
        let new_total = Mass::new(self.current_weight.as_kilograms() + item.weight.as_kilograms());
        
        if new_total.as_kilograms() > self.max_capacity.as_kilograms() {
            return Err("Payload capacity exceeded");
        }
        
        self.current_weight = new_total;
        self.items.push(item);
        
        Ok(())
    }
    
    /// Remove an item from the payload by index
    pub fn remove_item(&mut self, index: usize) -> Result<PayloadItem, &'static str> {
        if index >= self.items.len() {
            return Err("Item index out of bounds");
        }
        
        let item = self.items.remove(index);
        self.current_weight = Mass::new(self.current_weight.as_kilograms() - item.weight.as_kilograms());
        
        Ok(item)
    }
    
    /// Get the remaining capacity
    pub fn remaining_capacity(&self) -> Mass {
        Mass::new(self.max_capacity.as_kilograms() - self.current_weight.as_kilograms())
    }
    
    /// Get the current weight
    pub fn current_weight(&self) -> Mass {
        self.current_weight
    }
    
    /// Get the maximum capacity
    pub fn max_capacity(&self) -> Mass {
        self.max_capacity
    }
    
    /// Get a reference to all items
    pub fn items(&self) -> &[PayloadItem] {
        &self.items
    }
}

impl PayloadItem {
    /// Create a new PayloadItem
    pub fn new(name: impl Into<String>, weight: Mass) -> Self {
        Self {
            name: name.into(),
            weight,
            description: None,
        }
    }
    
    /// Set the description
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
    
    /// Get the name
    pub fn name(&self) -> &str {
        &self.name
    }
    
    /// Get the weight
    pub fn weight(&self) -> Mass {
        self.weight
    }
    
    /// Get the description
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }
} 