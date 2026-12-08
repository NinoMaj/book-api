fn average_page_count(page_counts: &[usize]) -> usize {
    page_counts.iter().sum::<usize>() / page_counts.len()
}

fn main() {
    let page_counts: Vec<usize> = Vec::new();
    println!("Average page count: {}", average_page_count(&page_counts));
}
