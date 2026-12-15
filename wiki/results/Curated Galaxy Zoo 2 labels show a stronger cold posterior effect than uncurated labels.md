---
type: result
summary: On Galaxy Zoo 2, the cold posterior effect is much stronger on a curated subset selected by labeller agreement than on an uncurated random subset.
rigor: empirical
provenance: published
source: "[[aitchison2021statistical]]"
locator: "Section 5.2"
assumes: ["[[Galaxy Zoo 2 classification]]", "[[Cross-entropy loss]]", "[[Stochastic gradient Langevin dynamics]]"]
shows: ["[[Cold posterior effect]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization]
review: draft
---

On Galaxy Zoo 2, the cold posterior effect is much stronger on the curated subset of images with the strongest labeller agreement than on an uncurated random subset; the relative changes in test log-likelihood and test error are several times larger for the curated subset.

```quote
We found some cold-posterior effects in uncurated data, which is not surprising because there may be other causes of cold-posteriors such as model-mismatch or biases in SGLD.
Critically though, we found much stronger cold-posterior effects for curated data than for uncurated data (Fig. 5BD).
Moreover, these plots tend to understate the differences between curated and uncurated data.
In particular, the proportional changes to the test-log-likelihood (which has an upper bound of zero) and the test error is for curated data is very large, with both changing by a factor of $\sim 3$ as temperature falls.
In contrast, proportional changes for test-log-likelihood and test-error are much smaller (only $\sim 20\%$).
```

## Method

The source forms an uncurated subset of 12,500 points drawn at random from the full Galaxy Zoo 2 dataset and a curated subset of the 12,500 most confident points by labeller agreement, balanced across classes, and splits each at random into 2,500 training points and 10,000 test points (Section 5.2). It runs stochastic gradient Langevin dynamics with code adapted from Zhang et al. (2019), using a ResNet18, momentum 0.9, a cyclic cosine learning rate schedule, 600-epoch cycles and 8 cycles, and evaluates test log-likelihood and test accuracy as functions of temperature (Section 5.2, Figure 5).

## Remarks

- The source reports some cold posterior effect on the uncurated subset too, and attributes it to other possible causes such as model misspecification or biases in SGLD.
