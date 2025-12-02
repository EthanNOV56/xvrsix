// #include "kernel/types.h"
// #include "kernel/stat.h"
// #include "user/user.h"

use kernel::*;

fn main(argc: i32, argv: [String]) -> ! {
    if argc != 2 {
        fprintf(2, "Usage: sleep seconds\n");
        exit(1);
    }
    let time = argv[1].parse::<i32>().unwrap();
    sleep(time);

    exit(0);
}
