use foo::{Foo, print_foo};

fn main() {
    let foo = Foo {
        name: String::from("John"),
        age: 30,
        special_ability: Some(String::from("Flying")),
        special_ability_color: Some(String::from("Blue")),
    };
    let foo2 = Foo {
        name: String::from("Jane"),
        age: 25,
        special_ability: None,
        special_ability_color: None,
    };
    let foo3 = Foo {
        name: String::from("Jamie"),
        age: 28,
        special_ability: Some(String::from("Invisibility")),
        special_ability_color: Some(String::from("yellow")),
    };
    let foo4 = Foo {
        name: String::from("Alex"),
        age: 35,
        special_ability: Some(String::from("Telepathy")),
        special_ability_color: Some(String::from("green")),
    };

    print_foo(&foo);
    print_foo(&foo2);
    print_foo(&foo3);
    print_foo(&foo4);
}
