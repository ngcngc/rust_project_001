//Fuction
fn show_monsters(monsters: &[&str]) {
	for monster	in monsters {
	println!("Moster: {}", monster);
	}
}


//Main
fn main() {
	//Declare variable
	let monsters: [&str; 4]	 = ["Goblin", "Orc", "Dragon", "Slime"];
	
	show_monsters(&monsters);
	
	println!("\nFirst:");
	show_monsters(&monsters[0..2]);
	
}