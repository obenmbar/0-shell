fn main() {
     let args =  std::env::args().skip(1).collect::<Vec<String>>();
      if args.is_empty() {
        eprintln!("mkdir: missing operand")
      }
    println!("hhh")
}