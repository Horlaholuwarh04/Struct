
    //ASSIGNMENT- Create a struct book with fields for title, author, and pages. and write a program to create two books and print their details 
    struct Book {
        title: String,
        author: String,
        pages: u32,
    }
fn main() {
let first_book: Book = Book {
    title: String::from(" Rust Programming Language"),
    author: String::from("Steve klabnik and Carlos Nicholas"), 
    pages:1537,
};


let second_book: Book = Book{
    title: String::from("Essentials of Social Media"), 
    author: String::from("Jeff Jarvis"),
    pages:7310
};
println!("");
    println!("The book named {} written by {} has {} pages, Y'all should check it out.", first_book.title,first_book.author, first_book.pages); 
println!("");
    println!("I Read {}'s book,named {} with {} pages.", second_book.author, second_book.title, second_book.pages);
