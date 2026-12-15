---
type: assumption
summary: Galaxy Zoo 2 galaxy images labelled by roughly fifty volunteers, with a curated subset of the most confident images and an uncurated random subset.
axis: [data, target]
source: "[[aitchison2021statistical]]"
locator: "Section 5.2"
review: draft
---

The data are galaxy images from Galaxy Zoo 2, each carrying classifications from roughly 50 labellers. The source compares two subsets of 12,500 images: an uncurated subset drawn at random from the full dataset, and a curated subset of the 12,500 most confident points by labeller agreement, balanced across classes. Each subset is split at random into 2,500 training points and 10,000 test points.

```quote
The most direct test of our theory is to evaluate the cold-posterior effect on real-world curated and uncurated datasets.
To this end, we used the Galazy Zoo 2 dataset (Willett et al., 2013), as the original dataset is not “curated” in our sense (the criteria for inclusion were e.g. brightness) and the dataset gives classifications from $\sim 50$ labellers.
We used a reduced label set for simplicity (see Appendix C).
[...]
Note that using our generative model directly would lead to drastically different class-balance in the curated and uncurated datasets, due to different levels of certainty for different classes.
To perform probabilistic inference, we used SGLD with code adapted from (Zhang et al., 2019).
```

## Remarks

- The source uses a reduced label set for simplicity (Section 5.2).
- The curated subset is the direct test of the unanimous-consensus model of [[Unanimous consensus curation]], because the points with the strongest labeller agreement are selected.
