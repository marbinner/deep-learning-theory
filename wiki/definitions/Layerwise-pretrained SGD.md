---
type: definition
kind: procedure
axis: algorithm
summary: The variant of stochastic gradient descent that Allen-Zhu and Li analyse, which adds the layers to training one at a time and warm-starts each copy by an SVD.
source: "[[allen2020backward]]"
locator: "Section 4, Algorithm 1 and Eq. (4.1)"
review: draft
---

**Layerwise-pretrained SGD** is the variant of stochastic gradient descent that [[allen2020backward]] analyses. In each inner iteration it draws one sample from the training distribution, computes the stochastic gradient of the regularized objective in the trainable matrices of the re-parameterized network, and moves against it with step length $\eta > 0$. It differs from vanilla SGD in three ways: the target error is halved whenever the empirical objective falls below a quarter of its square, which decreases the weight decay; training is divided into stages, and a deeper layer $\ell$ is added to the trainable set once the objective falls below a threshold, first its first matrix and then its second; and when the second matrix of a layer is added it is initialized from the singular value decomposition of the first rather than at random.

```quote
We divided Algorithm 1 into stages, where in each stage a deeper layer is added to the set of trainable variables. (When $\widetilde{\mathbf{Obj}}$ falls below ${\mathsf{Thres}_{{{\ell}},\vartriangle}}$, we add $\mathbf{W}_{\ell}$ to the set; when it falls below ${\mathsf{Thres}_{{{\ell}},\triangledown}}$, we add $\mathbf{K}_{\ell}$ to the set.)
This is known as layerwise pre-training and we use it to simplify analysis.
In practice, even when all the layers are trainable from the beginning, higher-level layers will not learn high-complexity signals until lower-level ones are sufficiently trained. “Layerwise pre-training” yields almost identical performance to “having all the layers trainable from the beginning” (see Figure 7 and Section 8.4), and sometimes has advantage [43].

- •

When $\mathbf{K}_{\ell}$ is added to the set of trainable variables (which happens only once per layer $\ell$), we apply a low-rank SVD decomposition to obtain a warm-start for distilling $\mathbf{K}_{\ell}$ using $\mathbf{W}_{\ell}$ for theoretical purpose.
This allows us to compute $k_{\ell}$ without knowing it in advance; it also helps avoid singularities in $\mathbf{K}_{\ell}$ which will make the analysis messier.
This SVD warm-start is invoked only $L$ times and is only for theoretical purpose. It serves little role in learning $G^{\star}$, and essentially all of the learning is done by SGD.1818
```

> [!notation]
> - $\varepsilon$ — the target error of the training run.

## Remarks

- The source calls the schedule "layerwise pre-training" and reports that it performs almost identically to training all layers from the start (Section 8.4, Figure 7); it is in the analysis to make the proof simpler, not because the result needs it in practice.
- The learning rate, the width of the trained layers and the number of samples are a negative power of $d/\varepsilon$, and a polynomial in $d/\varepsilon$, in the theorem; the thresholds and regularizer weights are set as in Eq. (4.1) of the source.
