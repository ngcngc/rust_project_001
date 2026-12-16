//Fuction
fn first_word(text: &str) -> &str {
	match text.find(' ') {
		Some(pos) => &text[0..pos],
		None => text,
	}
	
}

//Main
fn main() {
	//Declare
	let player1: &str = "Dragon Kinight";
	let player2: &str = "Mage";
	
	println!("Before: {}, {}", player1, player2);
	
	println!("\nUse Fuction: {}, {}", first_word(player1),
	first_word(player2));
	
	
}