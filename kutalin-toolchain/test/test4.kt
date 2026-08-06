#!include <system.io>;
class Point {
    let x = 10;
    let y = 20;
}
fun main() {
    let p = Point { x: 30, y: 40 };
    print(p.x);
    return 0;
}
