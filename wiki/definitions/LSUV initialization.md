---
type: definition
kind: object
family: initialization
summary: "Layer-sequential unit-variance initialization: orthonormal weights rescaled layer by layer so that each layer's output has variance one on a mini-batch."
axis: initialization
source: "[[mishkin2016all]]"
locator: "Abstract; Section 3, Algorithm 1"
distribution: orthogonal
variance-scaling: other
depth-scaled: no
variant-of: "[[Orthogonal initialization]]"
review: draft
---

**LSUV initialization** (layer-sequential unit-variance initialization) initializes the weights of a network in two steps. First, the weight matrix $W^{(l)}$ of every convolution or fully connected layer is filled with an orthonormal matrix, as in [[Orthogonal initialization]]. Then the layers are visited from the first to the last; for each, a forward pass is made on a mini-batch, the variance of the layer's output $A^{(l)}$ is measured, and the weights are divided by its square root,

$$W^{(l)} \leftarrow \frac{W^{(l)}}{\sqrt{\operatorname{Var}(A^{(l)})}},$$

until the output variance is within a tolerance $\tau$ of one, $|\operatorname{Var}(A^{(l)})-1| < \tau$, or a maximum number of trials $T$ is reached. The scale of each layer is thus data-driven: it is measured on a mini-batch rather than derived from the fan-in.

> [!notation]
> - $A^{(l)}$ — the output of layer $l$ on the mini-batch on which its variance is measured.
> - $\tau$ — the tolerance on the output variance of a layer, which the source writes `Tol_var`.
> - $T$ — the maximum number of scaling trials for one layer, which the source writes `T_max`.

```quote
Layer-sequential unit-variance (LSUV) initialization – a simple method for weight initialization for deep net learning – is proposed. The method consists of the two steps. First, pre-initialize weights of each convolution or inner-product layer with orthonormal matrices. Second, proceed from the first to the final layer, normalizing the variance of the output of each layer to be equal to one.
```

## Remarks

- The source writes `L` for a convolution or fully connected layer, `W_L` for its weights and `B_L` for its output; the wiki writes $W^{(l)}$ and $A^{(l)}$.
- The orthonormal pre-initialization is the one of Saxe et al. (2014): the weights are filled with Gaussian noise of unit variance and then replaced by one of the components of a QR or SVD decomposition, which is orthonormal (Section 3). The source reports that replacing this pre-initialization with Gaussian noise led to a small but consistent decrease in performance (Section 3).
- `distribution` records the orthonormal pre-initialization. `variance-scaling` is `other` because the weights are divided by the square root of the measured variance of the layer's output, not by a width. `depth-scaled` is `no` because the same rule is applied at every layer and no factor of the depth enters, although the scales of the layers differ (Tables 8 and 9).
- The source says that the tolerance has no noticeable influence on performance for values between 0.01 and 0.1, that the desired variance was reached in 1 to 5 iterations, and that the maximum number of trials was never reached (Section 3). It reports no difference between small and large mini-batches for the variance estimate, except the extreme case of a batch of two (Appendix A.1).
- The source describes the scheme as an orthonormal initialization combined with batch normalization performed only on the first mini-batch, and reports that an LSUV-initialized FitNet-4 is about as accurate as a batch-normalized one on CIFAR-10, while saying that it does not claim that batch normalization can always be replaced by initialization (Section 3 and Section 5.2).
