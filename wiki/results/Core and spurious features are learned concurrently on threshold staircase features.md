---
type: result
summary: "On threshold staircase Boolean features, a two-layer network learns the core and spurious features concurrently rather than in separated spurious-then-core phases."
rigor: empirical
provenance: published
source: "[[qiu2024complexity]]"
locator: "Section 1, introduction, and Section 3, finding R5"
assumes: ["[[Boolean spurious feature dataset]]", "[[Online batches from the data distribution]]", "[[Cross-entropy loss]]", "[[PyTorch default uniform initialization]]"]
models: ["[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]"]
unreported: []
about: ["[[Learning order from the data distribution]]"]
review: draft
---

On the Boolean spurious feature data of [[Boolean spurious feature dataset]] when the core and spurious features are threshold staircase functions rather than parities, a two-layer ReLU network of width 100 trained by batch SGD with [[Cross-entropy loss|cross-entropy]] in the online setting learns the core and spurious features concurrently: the training curves do not show a clean spurious-then-core phase separation, and the degree to which each feature is learned depends on their relative complexity and on the correlation strength. The source reports that the common assumption of a separated early spurious phase fails on this data, and that two-stage debiasing algorithms that rely on an early spurious spike have low minority-group Jaccard score on the staircase dataset (finding R5).

```quote
The common assumption that the learning phase is separated into spurious feature learning and then core feature learning can lead to complete failure of various debiasing algorithm. [26, 30, 46, 34, 53] heavily depend on early learning of shortcut features and make an implicit assumption of a clear-cut separation between the learning phases of core and spurious features. We show that this assumption is generally incorrect and provide an insightful counterexample to demonstrate how such algorithms can fail completely. Staircase functions—a category of functions characterized by their hierarchical structure and learning curves similar to those in real datasets—illustrate that both core and spurious features are learned concurrently. The degree to which core and spurious features are learned is influenced by their relative complexity and correlation strength. This observation challenges the effectiveness of widely adopted machine learning algorithms.
```

## Method

The source uses the threshold staircase function $sc_d(x) = 1$ if $x_1 + x_1 x_2 + \cdots + x_1 \cdots x_d \ge 0$ and $-1$ otherwise, which is unbiased when $d$ is odd and whose Fourier coefficients are learned from low to high degree (Section 2, Figure 2). It compares the dynamics of core and spurious correlations and of decoded correlations on staircase, parity and semi-synthetic datasets with a two-layer width-100 network trained online by batch SGD with cross-entropy, and measures the minority-group detection of debiasing algorithms on the staircase task (finding R5 and Appendix D.1). The networks were initialized uniformly using PyTorch's default, with no bounds or scale stated (Appendix C.1).

## Remarks

- The result is an empirical contrast with the parity case, where the spurious feature is learned first and the phases separate by a spike in spurious correlation (finding R5).
- The source does not show that every staircase task has concurrent learning; it reports the phenomenon for its threshold staircase functions and the relative complexity and correlation strengths tested.
- The source also finds that the network splits into separate core and spurious subnetworks on the staircase task (finding R2), so concurrency in time does not mean that one subnetwork represents both features.
