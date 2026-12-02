pub async fn first_bad_version<F, Fut>(mut low: u32, mut high: u32, mut is_bad: F) -> laravel::Result<u32>
where
    F: FnMut(u32) -> Fut,
    Fut: Future<Output = laravel::Result<bool>>,
{
    while low < high {
        let middle = low + (high - low) / 2;

        if is_bad(middle).await? {
            high = middle;
        } else {
            low = middle + 1;
        }
    }

    Ok(low)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn finds_the_first_bad_version_with_few_probes() {
        let mut probes = 0;

        let version = first_bad_version(1, 1 << 20, |version| {
            probes += 1;
            async move { Ok(version >= 21) }
        })
        .await
        .unwrap();

        assert_eq!(version, 21);
        assert!(probes <= 21, "probed {probes} times");
    }

    #[tokio::test]
    async fn the_last_version_can_be_the_first_bad_one() {
        let version = first_bad_version(1, 100, |version| async move { Ok(version >= 100) })
            .await
            .unwrap();

        assert_eq!(version, 100);
    }
}
