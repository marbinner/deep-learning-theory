---
type: assumption
summary: The experiments use MNIST1D, a downscaled version of MNIST, as the main dataset.
axis: data
source: "[[singh2022phenomenology]]"
locator: "Section 4.3 and Appendix C.1"
review: draft
---

The experiments primarily use MNIST1D, a downscaled version of the MNIST handwritten-digit dataset whose inputs have dimension $d = 40$ and whose labels have $C = 10$ classes.

```quote
In terms of the dataset, we primarily utilize MNIST1D (Greydanus, 2020), which is a downscaled version of MNIST yet designed to be significantly harder than the usual version.
```

> [!notation]
> - $C$ — the number of classes or output targets.

## Remarks

- The guideline also reports results on downsampled CIFAR-10 and MNIST; those datasets are separate conditions in the wiki.
- The input dimension and number of classes are in Appendix C.1 of the source.
