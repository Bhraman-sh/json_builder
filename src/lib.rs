mod json {
    use arena_allocator::Arena;

    #[derive(Debug, PartialEq, Copy, Clone)]
    pub enum JsonValue<'a>{
        Null,
        Bool(bool),
        Number(f64),
        String(&'a str),
        Array(&'a[JsonValue<'a>]),
        Object(&'a[(&'a str, JsonValue<'a>)]),
    }

    pub fn alloc_str<'a>(string: &str, arena: &mut Arena) -> &'a str {
        let ptr;
        let len = string.len();

        unsafe {
            ptr = arena.alloc(len, 1 as usize);

            std::ptr::copy_nonoverlapping(string.as_ptr(), ptr, len);

            let slice = std::slice::from_raw_parts(ptr, len);

            std::str::from_utf8_unchecked(slice)
        }
    }

    pub fn allocate_array<'a>(elements: &[JsonValue <'a>], arena: &'a mut Arena) -> &'a [JsonValue<'a>]{
        let ptr;
        let align = std::mem::align_of::<JsonValue<'a>>();
        let count = elements.len();
        let size =  count * std::mem::size_of::<JsonValue<'a>>();

        unsafe {
            ptr = arena.alloc(size, align) as *mut JsonValue;

            std::ptr::copy_nonoverlapping(elements.as_ptr(), ptr, count);

            std::slice::from_raw_parts(ptr, count)
        }
    }

    pub fn alloc_object<'a>(objects: &[(&'a str, JsonValue<'a>)], arena: &mut Arena) -> &'a [(&'a str, JsonValue<'a>)] {
        let ptr;
        let align = std::mem::align_of::<(&str, JsonValue<'a>)>();
        let count = objects.len();
        let size = std::mem::size_of::<(&str, JsonValue<'a>)>() * count;

        unsafe {
            ptr = arena.alloc(size, align) as *mut (&str, JsonValue);

            std::ptr::copy_nonoverlapping(objects.as_ptr(), ptr, count);

            std::slice::from_raw_parts(ptr, count)
        }
    }
}

use arena_allocator::Arena;

use crate::json::{alloc_str, allocate_array, alloc_object, JsonValue};

pub struct JsonBuilder {
    arena: Arena,  // hidden inside
}

impl JsonBuilder {
    /// Create a builder with a fixed-size arena.
    pub fn new(size: usize) -> JsonBuilder {
        let arena = Arena::new(size);

        JsonBuilder {
            arena,
        }
    }

    /// Build a string value.
    pub fn string<'a>(&mut self, s: &str) -> JsonValue<'a> {
        let string = alloc_str(s, &mut self.arena);

        JsonValue::String(string)
    }

    /// Build a number value.
    pub fn number(&mut self, n: f64) -> JsonValue<'_> {
        JsonValue::Number(n)
    }

    /// Build a boolean value.
    pub fn boolean<'a>(&mut self, b: bool) -> JsonValue<'a> {
        JsonValue::Bool(b)
    }

    /// Build null value.
    pub fn null(&mut self) -> JsonValue<'_> {
        JsonValue::Null
    }

    /// Build an array of values.
    pub fn array<'a>(&'a mut self, elems: &'a [JsonValue<'a>]) -> JsonValue<'a> {
        let array = allocate_array(elems, &mut self.arena);

        JsonValue::Array(array)
    }

    /// Build an object (key–value pairs).
    pub fn object<'a>(&'a mut self, fields: &'a [(&str, JsonValue<'a>)]) -> JsonValue<'a> {
        let object = alloc_object(fields, &mut self.arena);

        JsonValue::Object(object)
    }

    /// Reset the builder (clears arena).
    pub fn reset(&mut self) {
        unsafe {
            self.arena.reset();
        }
    }

}

pub fn print_json(json: &JsonValue) -> String {
    match json {
        JsonValue::Null => format!("_"),
        JsonValue::Bool(bool) => format!("{}", bool),
        JsonValue::Number(float) => format!("{}", float),
        JsonValue::String(s) => format!("{:?}", s),
        JsonValue::Array(array) => {
            let mut string: String = String::from("");

            for a in *array {
                string.push_str(format!("{}, ", print_json(a)).as_str());
            }

            string.truncate(string.len() - 2);
            format!("[{}]", string)
        },
        JsonValue::Object(object) => {
            let mut string: String = String::from("{\n");

            for (str, json) in *object {
                string.push_str(format!("\t{}: {},\n", str, print_json(json)).as_str());
            }
            string.truncate(string.len() - 2);
            string.push_str("\n}");

            string
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strings_test() {
        let mut json_builder = JsonBuilder::new(2048);

        let my_json = json_builder.string("Hello");

        assert_eq!(my_json, JsonValue::String("Hello"));
    }

    #[test]
    fn strings_test1() {
        let mut json_builder = JsonBuilder::new(2048);

        let my_json1 = json_builder.string("Hello");
        let my_json2 = json_builder.string("World");
        let my_json3 = json_builder.string("Worlds");

        assert_eq!(my_json1, JsonValue::String("Hello"));
        assert_eq!(my_json2, JsonValue::String("World"));
        assert_eq!(my_json3, JsonValue::String("Worlds"));
    }

    #[test]
    fn array_test() {
        let mut json_builder = JsonBuilder::new(2048);

        let my_json1 = json_builder.string("Hello");
        let my_json2 = json_builder.string("World");

        let my_json_array = [my_json1, my_json2];

        let my_json = json_builder.array(&my_json_array);

        let json_array_ref = &[JsonValue::String("Hello"), JsonValue::String("World")];
        assert_eq!(my_json, JsonValue::Array(json_array_ref));
    }

    #[test]
    fn object_test() {
        let mut json_builder = JsonBuilder::new(2048);

        let json1 = json_builder.string("Bhraman");
        let json2 = json_builder.string("23");

        let json_object1 = ("name", json1);
        let json_object2 = ("age", json2);

        let object = [json_object1, json_object2];

        let json = json_builder.object(&object);
        let json_test = &[("name", JsonValue::String("Bhraman")), ("age", JsonValue::String("23"))];

        assert_eq!(json, JsonValue::Object(json_test));
    }

    #[test]
    fn random_print_test() {
        let mut json_builder = JsonBuilder::new(2048);
        let json1 = json_builder.string("Bhraman");
        let json2 = json_builder.string("23");
        let json3 = json_builder.boolean(true);

        let json_object1 = ("name", json1);
        let json_object2 = ("age", json2);
        let json_object3 = ("is_student", json3);

        let object = [json_object1, json_object2, json_object3];

        let json = json_builder.object(&object);

        let hello = print_json(&json);

        println!("{hello}");
        assert_eq!(hello, "[\"Bhraman\", \"Shrestha\"]");
    }
}
