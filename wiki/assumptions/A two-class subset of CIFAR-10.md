---
type: assumption
summary: The experiment uses CIFAR-2, the first two classes of CIFAR-10, as its image classification dataset.
axis: [data, target]
source: "[[arora2019exact]]"
locator: "Appendix B"
review: draft
---

The experiment uses a two-class subset of [[CIFAR-10]] called CIFAR-2: the first two classes of CIFAR-10, airplane and automobile. The task is classification into those two classes.

```quote
We compare the performances of the exact kernels and the random kernels on a CIFAR-2 dataset, i.e., the first two class in CIFAR-10.
```

## Remarks

- The source defines CIFAR-2 only as the first two classes of CIFAR-10 (Appendix B); it does not describe a separate split or additional preprocessing in that appendix.
