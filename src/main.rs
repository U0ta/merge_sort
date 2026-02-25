use std::fs;

fn get_numbers(path: String) -> Vec<i32> {
    let contents = fs::read_to_string(path).expect("Failed to read file");
    contents
        .split_whitespace()
        .map(|s| s.parse::<i32>().expect("Failed to parse number"))
        .collect()
}

fn write_numbers(path: String, numbers: Vec<i32>) {
    let contents = numbers
        .iter()
        .map(|n| n.to_string())
        .collect::<Vec<String>>()
        .join(" ");
    fs::write(path, contents).expect("Failed to write file");
}

fn merge(left: Vec<i32>, right: Vec<i32>) -> Vec<i32> {
    let mut merged = Vec::new();
    let mut i = 0;
    let mut j = 0;
    while i < left.len() && j < right.len() {
        if left[i] <= right[j] {
            merged.push(left[i]);
            i += 1;
        } else {
            merged.push(right[j]);
            j += 1;
        }
    }  
    merged.extend(&left[i..]);
    merged.extend(&right[j..]);
    merged
}

fn merge_sort(arr: Vec<i32>) -> Vec<i32> {
    let length = arr.len();
    if length <= 1 {
        return arr;
    }

    let middle = length / 2;
    let left_half = merge_sort(arr[..middle].to_vec());
    let right_half = merge_sort(arr[middle..].to_vec());

    merge(left_half, right_half)
}


fn main() {
    let mut arr = get_numbers("numbers.txt".to_string()); // Ебошим путь к файлу с числами относительно бинарника
    println!("{:?}", arr);
    arr = merge_sort(arr);
    println!("{:?}", arr);

    write_numbers("sorted_numbers.txt".to_string(), arr); // Ебошим путь к файлу для записи отсортированных чисел относительно бинарника
}
