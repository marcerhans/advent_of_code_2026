const INPUT: &str = include_str!("input");

pub fn run() {
    let mut numbers: Vec<(u32, u32)> = vec![];

    for line in INPUT.lines() {
        let number = line.parse::<u32>().unwrap();
        let mut found = numbers
            .iter_mut()
            .find(|(number_, _frequency)| *number_ == number);

        if let Some((_, frequency)) = &mut found {
            *frequency += 1;
        } else {
            numbers.push((number, 1));
        }
    }

    numbers.sort_by(|(_an, af), (_bn, bf)| bf.cmp(af));
    let top_three_product: u32 = numbers.iter().take(3).map(|(n, _f)| n).product();
    println!("Answer (1): {top_three_product}");

    numbers.sort_by(|(_an, af), (_bn, bf)| af.cmp(bf));
    let top_three_product: u32 = numbers.iter().take(3).map(|(n, _f)| n).product();
    println!("Answer (2): {top_three_product}");
}
