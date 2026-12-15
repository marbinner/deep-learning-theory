---
type: assumption
summary: CIFAR-10 images each labelled by about fifty human annotators, with the CIFAR-10 training and test splits exchanged.
axis: [data, target]
source: "[[aitchison2021statistical]]"
locator: "Section 5.3"
review: draft
---

The training set consists of the 10,000 CIFAR-10 test images, each with around 50 human labels from CIFAR-10H; the test set consists of the 50,000 original CIFAR-10 training images with their single labels. The comparison is with training on the same 10,000 images under their single CIFAR-10 labels.

```quote
Next, we trained a neural network on the $\sim 50$ labels provided by the CIFAR-10H dataset.
As these labels are provided for the test-set with 10,000 images, this required us to swap the identities of the test and training sets (so that our training set consisted of 10,000 points, each with around 50 labels, and the test set consists of 50,000 points, with the single label from the original CIFAR-10 dataset).
We compared against training with the standard CIFAR-10 test set, containing the same images but only with a single label.
```

## Remarks

- The source adjusts the learning rate by the number of labellers so that the effective step size matches the single-label comparison (Section 5.3).
- Because each image carries many labels, the likelihood is in effect much stronger than the single-label likelihood, which is the counterpart of curation when all labels are kept.
