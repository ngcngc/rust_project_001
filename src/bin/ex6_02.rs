//Function heal
fn heal_hp(current_hp: i32, heal: i32) -> i32 {
	let hp = current_hp + heal;
	
	if hp > 100 {
		100
	} else {
		hp
	}
}



//Main
fn main() {
	let current_hp: i32 = 80;
	let heal: i32 = 30;
	
	let hp = heal_hp(current_hp, heal);
	
	println!("==================\n");
	println!("HP: {}", hp);
	println!("\n==================");

}