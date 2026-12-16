---
type: result
summary: "On dimension-784 patterns, dense associative memory capacity grows exponentially with Hamming separation, and feature correlations lower it at fixed separation more at higher polynomial degree."
rigor: empirical
provenance: published
source: "[[bielmeier2025effects]]"
locator: "Abstract, Sections 3 and 4, Figures 1 and 2"
assumes: ["[[Binary patterns with controlled Hamming separation]]", "[[Dense associative memory]]", "[[Zero-error retrieval of stored patterns]]", "[[One asynchronous update]]", "[[Initialization at the stored pattern]]"]
unreported: [objective]
models: ["[[Hopfield network]]"]
review: draft
---

Consider a dense associative memory of $N = 784$ units with a rectified polynomial activation of degree between $6$ and $38$ (step $2$ above $11$), storing patterns from either skewed independent Rademacher coordinates or binarized MNIST grouped into subsets of $s = 50$ patterns with controlled average Hamming separation, initialized at each stored pattern and tested by one asynchronous update with zero allowed error. Across these conditions the source finds empirically that memory capacity grows exponentially with the average Hamming separation in both datasets; that at a fixed separation synthetic skewed Rademacher patterns achieve consistently higher capacity than binarized MNIST patterns; and that the capacity of the correlated MNIST data relative to synthetic data drops increasingly with polynomial degree, while higher separation somewhat mitigates that gap.

```quote
Our experiments confirm that memory capacity scales exponentially with increasing separation in the input space. Feature correlations do not alter this relationship fundamentally, but reduce capacity slightly at constant separation. This effect is amplified at higher polynomial degrees in the energy function, suggesting that Associative Memory is more limited in depicting higher-order interactions between features than patterns.
```

## Method

The source constructs two datasets (Section 3 of the source): 50 subsets of 50 skewed i.i.d. Rademacher patterns with distribution parameter taken in $(0.5, 1]$ in steps of $0.01$, and 53 subsets of 50 binarized MNIST images at threshold $128$ selected by a greedy hill-climbing procedure to control average Hamming distance. For each configuration of polynomial degree and subset, it computes the memory capacity by binary search for the largest number of patterns in the subset such that the dense associative memory stores and retrieves the first that many patterns perfectly, with normalized inner product one after one asynchronous update from each pattern in question. Capacities above 49 are excluded because subsets contain only 50 patterns and the binary search saturates at 50 (Section 3, Capacity Measurement). The source runs the experiments in 32-bit floating point with the Apple MLX framework and varies the mean separation and polynomial degree while fixing the input dimension at $784$ (Sections 3 and 4 and Appendix A.2). The source reports no training objective: it stores the input patterns in memory instead of training weights (Section 3, Model Setup).

## Remarks

- Capacity values above 49 are not resolved because each constructed subset has only 50 patterns; the exponential scaling with separation is also reported in Appendix A.1 of the source.
- The claim that feature correlations reduce capacity is empirical for these two datasets and this dense associative memory architecture; the source leaves a rigorous theoretical explanation to future work (Section 5).
- The comparison at constant separation is between binarized MNIST feature correlations and skewed synthetic patterns; the source does not claim that all correlated datasets behave identically.
