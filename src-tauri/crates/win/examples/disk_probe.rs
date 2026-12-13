fn main() {
    for d in glasswork_win::storage::disks() {
        println!("{d:?}");
    }
}
