fn main(argc: i32, argv: &[&str]) -> ! {
    if argc != 2 {
        fprintln("Usage: sleep seconds");
        exit(1);
    }
    let time = argv[1].parse().unwrap();
    sleep(time);
    exit(0);
}
