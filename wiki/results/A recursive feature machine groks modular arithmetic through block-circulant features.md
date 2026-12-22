---
type: result
summary: "A Recursive Feature Machine with a quadratic or Gaussian kernel groks modular arithmetic: its test accuracy stays near zero for the first several iterations and then rises sharply, while its features develop a block-circulant structure."
rigor: empirical
provenance: published
source: "[[mallinar2024emergence]]"
locator: "Section 3, Observation 1"
assumes: ["[[Modular arithmetic task (definition)]]", "[[Recursive feature machine]]", "[[Kernel ridge regression (definition)]]"]
shows: ["[[Grokking]]"]
supports: ["[[On algorithmic tasks test accuracy waits for a structured representation that fitting the training set does not need]]"]
about: ["[[Average gradient outer product]]", "[[Grokking]]"]
review: draft
---

A [[Recursive feature machine]] with the quadratic or the Gaussian Mahalanobis kernel, trained on modular addition, subtraction, multiplication and division with modulus $p = 61$, exhibits grokking. The kernel regressions are solved exactly, so the training loss is zero and the training accuracy is one hundred percent from the first iteration; the test accuracy stays near zero and the test loss approximately constant for the first several iterations, and then rises sharply to one hundred percent. The features do not wait for the rise: during the first iterations, while the test loss does not improve, the deviation of the feature matrix from a circulant structure falls gradually. The square root of the average gradient outer product of the final iteration, the feature matrix, has a block-circulant structure that matches the Fourier structure of the modular tasks: for addition and subtraction the feature matrix is of the form

$$M^\star = \begin{pmatrix} A & C^\top \\ C & A \end{pmatrix},$$

with $A$ and $C$ circulant blocks; for multiplication and division the blocks are circulant only after reordering the rows and columns by the discrete logarithm.

> [!notation]
> - $M^\star$ — the feature matrix of the Recursive Feature Machine at its final iteration, the square root of the average gradient outer product of the fitted predictor; the source writes it `M^*`.
> - $A$, $C$ — the circulant blocks of the feature matrix of the Recursive Feature Machine on modular addition and subtraction; for multiplication and division they are circulant after reordering by the discrete logarithm.

```quote
As we solve kernel ridgeless regression exactly, all iterations of RFM result in zero training loss and 100% training accuracy. The top two rows of Fig. 2A show that the first several iterations of RFM result in near-zero test accuracy and approximately constant, large test loss. [...] continuing to iterate RFM leads to a dramatic, sharp increase to 100% test accuracy and a corresponding decrease in the test loss later in the iteration process. [...] We find that for the first 10 iterations, while the training loss is numerically zero and the test loss does not improve, circulant deviation exhibits gradual, nearly linear, improvement. [...] Feature matrix $M^{*}\in\mathbb{R}^{2p\times 2p}$ at the final iteration of RFM on modular addition/subtraction is of the form $\displaystyle M^{*}=\begin{pmatrix}A&C^{\top}\\ C&A\end{pmatrix},$
```

## Remarks

- The paper shows that grokking in the Recursive Feature Machine and in two-layer neural networks on modular arithmetic relies on the same principles: block-circulant features learned gradually through the [[Average gradient outer product (definition)|average gradient outer product]], while the training and test losses give no sign of the transition. The features that emerge are block-circulant, the structure the modular tasks need, and they are not low rank, unlike the multi-index models for which the AGOP was first proposed as a dimension-reduction tool.
- The block-circulant structure is an observation of the final feature matrices, read off plots and summarized by a circulant deviation metric; the paper states no theorem that training must find it, and the transition happens after about eight iterations for the modulus used.
- The experiments are at one modulus ($p = 61$) on four tasks, with the kernel and bandwidth chosen per task family; the paper reports that the AGOP alignment and the circulant deviation improve gradually during the plateau, before the test accuracy moves.
- This is the empirical counterpart of the mechanism of [[Deep RFM converges exponentially to a collapsed Gram matrix in the high-dimensional limit]] and [[The right singular structure of a layer causes most of the within-class variability collapse in trained networks]]: the AGOP reads the task's structure off the fitted predictor and projects the data onto it.
- The authors argue from this that a passage from a lazy to a rich regime "cannot serve as a general explanation of grokking" (Section 6). For their neural networks they are more careful: they "have not observed significant evidence" of such a passage. [[Grokking arises when a network first fits in the lazy regime and leaves it late]] claims to be sufficient and not necessary, so the two can both hold.
- The authors make the same argument against explanations by the size of the weights or by the efficiency of circuits: these "cannot account for the phenomena described in our work", because this machine is not a neural network (Section 6). This bears on whether [[Grokking comes from a weight norm that starts too high and has to fall to a critical value]] and [[Grokking occurs when a slowly learned generalising circuit is more norm-efficient than the memorising one]] are general, and not on whether they hold for networks.
