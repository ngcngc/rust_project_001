fn main() {
	//Declare variable
	let monsters = [
		"Goblin",
		"Orc",
		"Dead",
		"Dragon",
		"Dead",
		"Slime",
	];
	
	//Processing
	for n in monsters {
		if n == "Dead" {
			continue;
		}
		
		println!("{}", n);
		
		if n == "Dragon" {
			println!("Boss Detected !");
		}	
	}
	
	
	
	
	
	
	
	
	
	
	
	
	
}