use hello_world::hello;
use hello_wrapper::hello_wrapper;

fn main() {
    println!("{}", hello());
    println!("{}", hello_wrapper());
    assert_eq!(hello(), hello_wrapper());
}