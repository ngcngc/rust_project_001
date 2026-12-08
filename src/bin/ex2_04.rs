fn main() {
	//Declare variables
	const MAX_HP: i32 = 150;
	let mut knight_hp: i32 =150;
	let enemy_damage: i32 = 35;
	let knight_defense: i32 = 10;
	
	//HP Kinght before
	println!("HP Knight before: {}", knight_hp);
	
	
	//Enemy attack Knight
	println!("Enemy attack Knight !");
	let actual_damage = (enemy_damage - knight_defense).max(0);
	knight_hp = (knight_hp - actual_damage).max(0);
	
	
	//HP Knight after
	println!("HP Knight after: {}/{}", knight_hp, MAX_HP);
	
	
	
	
	
	
	
	
	
}