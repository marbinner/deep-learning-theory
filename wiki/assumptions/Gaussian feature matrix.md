---
type: assumption
summary: The first-layer weights of a random features model are independent Gaussian vectors of variance one over the input dimension.
axis: initialization
source: "[[hu2022universality]]"
locator: "Assumption (A.8)"
review: draft
---

The first-layer weights $w_1, \dots, w_m$ of the [[Random features model (definition)|random features model]] are independent draws from the centred Gaussian distribution with covariance $I_d/d$, and they are independent of the inputs. They are drawn once and are not trained. Two of them have inner product of order $1/\sqrt{d}$, so the weight vectors are nearly orthogonal in the limit.

```quote
The columns of the feature matrix $\boldsymbol{F}=[\boldsymbol{f}_{1},\boldsymbol{f}_{2},\ldots,\boldsymbol{f}_{p}]$ are independent Gaussian random vectors: $\boldsymbol{f}_{i}\overset{\text{i.i.d.}}{\sim}\mathcal{N}(\boldsymbol{0},\tfrac{1}{d}\boldsymbol{I}_{d})$ for $1\leq i\leq p$. Moreover, $\boldsymbol{F}$ is independent of the latent input variables $\left\{\boldsymbol{g}_{t}\right\}$.
```

## Remarks

- The source says that its proof extends to independent sub-Gaussian columns, and that it expects the technique to work for deterministic feature matrices that satisfy its conditions (64) and (65). The only place its proof uses the randomness of the feature matrix is the bound on the $\ell_\infty$ norm of the optimal weight vector in its Lemma 23 and Proposition 2.
- The condition fixes the scale of the features: with standard Gaussian inputs, $w_j^\top x$ is a standard normal variable, so the activation is applied to an argument of order one. [[First-layer weights uniform on the sphere]] is the same normalization for weights and inputs of norm $\sqrt{d}$, where the argument is divided by $\sqrt{d}$.
- The source writes the weights as the columns `\boldsymbol{f}_i` of a matrix `\boldsymbol{F}`, the inputs as `\boldsymbol{g}_t` and the number of features as `p`.
