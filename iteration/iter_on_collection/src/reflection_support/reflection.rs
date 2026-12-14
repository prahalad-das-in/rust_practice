use std::any::Any;

// 1. Require `Any` on your trait
pub trait ReflectionEnum: Any {
    fn into_any(self: Box<Self>) -> Box<dyn Any>;
}

pub trait ReflectionObject {}
pub struct PestStringSerialized<'a> {
    pub pest_serialized: &'a String,
}
pub struct SerdeJsonSerialized<'a> {
    pub pest_serialized: &'a String,
}
pub fn parse_into_int(data: &str, field: &str) -> Result<i32, String> {
    data.parse::<i32>()
        .map_err(|_| format!("Data issue in {} while mapping it into {}", data, field))
}
pub fn parse_into_f64(data: &str, field: &str) -> Result<f64, String> {
    data.parse::<f64>()
        .map_err(|_| format!("Data issue in {} while mapping it into {}", data, field))
}
pub fn parse_into_string(data: &str, field: &str) -> Result<String, String> {
    Ok(data.to_string())
}
pub fn parse_into_bool(data: &str, field: &str) -> Result<bool, String> {
    data.parse::<bool>()
        .map_err(|_| format!("Data issue in {} while mapping it into {}", data, field))
}
pub fn unsupported(name: &str) -> Result<(), String> {
    Err(format!("unimplemented params {} for this object", name))
}
pub trait Reflection {
    fn set(&mut self, name: &str, value: &String) -> Result<(), String> {
        Err(format!("unimplemented params {} for this object", name))
    }
    fn set_pest(
        &self,
        name: &str,
        value: &PestStringSerialized,
    ) -> Result<Box<dyn ReflectionEnum>, String> {
        Err(format!("unimplemented params {} for this object", name))
    }
    fn set_serde_json(
        &self,
        name: &str,
        value: &SerdeJsonSerialized,
    ) -> Result<Box<dyn ReflectionEnum>, String> {
        Err(format!("unimplemented params {} for this object", name))
    }
    fn get_i32(&self, name: &str) -> Result<Option<i32>, String> {
        Err(format!("unimplemented params {} for this object", name))
    }
    fn get_ref_string(&self, name: &str) -> Result<Option<&String>, String> {
        Err(format!("unimplemented params {} for this object", name))
    }
    fn get_f64(&self, name: &str) -> Result<Option<f64>, String> {
        Err(format!("unimplemented params {} for this object", name))
    }
    fn get_bool(&self, name: &str) -> Result<Option<bool>, String> {
        Err(format!("unimplemented params {} for this object", name))
    }
    fn get_struct(&self, name: &str) -> Result<Box<dyn ReflectionEnum>, String> {
        Err(format!("unimplemented params {} for this object", name))
    }
}
