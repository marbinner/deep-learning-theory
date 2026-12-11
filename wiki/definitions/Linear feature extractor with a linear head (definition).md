---
type: definition
kind: object
summary: A predictor that applies a linear feature extractor to the input and a linear head to the features, the model in which fine-tuning is analysed.
axis: architecture
source: "[[kumar2022fine]]"
locator: "Section 3.1"
review: draft
---

A **linear feature extractor with a linear head** maps an input $x \in \mathbb{R}^d$ to

$$f_{v,\Phi}(x)=v^\top \Phi x,$$

where $\Phi \in \mathbb{R}^{\kappa \times d}$ is the feature extractor, with $\kappa$ features, and $v \in \mathbb{R}^{\kappa}$ is the head. Before adaptation the extractor is pretrained to $\Phi_0$ and the head starts at $v_0$. When the rows of $\Phi$ are orthonormal, its row space is a $\kappa$-dimensional subspace of $\mathbb{R}^d$.

```quote
In this section, we study models where the feature extractor is linear, i.e. $f_{v,B}(x)=v^{\top}Bx$ where $B\in\mathcal{B}=\mathbb{R}^{k\times d}$, and $v\in\mathcal{V}=\mathbb{R}^{k}$. [...] As in prior work (Tripuraneni et al., 2020) suppose $B_{\star},B_{0}$ have been orthogonalized to have orthonormal rows.
```

> [!notation]
> - $\kappa$ — the number of pretrained features.
> - $\Phi$ — the feature extractor.
> - $v$ — the linear head.
> - $\Phi_0$ — the pretrained feature extractor.
> - $v_0$ — the head at initialization.

## Remarks

- The output is linear in the input, $f_{v,\Phi}(x)=w^\top x$ with $w=\Phi^\top v$, so the model is a linear predictor; its parameterization as a product of two matrices is what makes the training trajectory depend on the initialization. The source calls it a two-layer linear network (Section 1).
- The source writes the head as `v` and the extractor as `B`, as this note does; it writes the input dimension as `d` and the number of features as `k`.