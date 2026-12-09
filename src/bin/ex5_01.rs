fn main() {
	//Declare variable
	let mut countdown: i32 = 10;
	
	//Processing
	while countdown > 0 {
		println!("{}", countdown);
		
		if countdown == 1 {
			println!("Start Game !");
			break;
		}
		countdown -= 1;
	}
	
}