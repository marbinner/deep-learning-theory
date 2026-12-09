---
type: assumption
summary: The labels of the training data are the output of some parameter setting of the two-layer linear network.
axis: target
source: "[[li2022analyzing]]"
locator: "Appendix C.1"
review: draft
---

The training labels are exactly realized by the network: there are parameters $a^\star$ and $W^\star$ with

$$Y^\top = a^{\star\top} W^\star X,$$

where $Y$ holds the labels of the $n$ training examples and $X$ the training inputs. The source adds that, with $n \gg d$, the matrix $X^\top X$ cannot be full rank, and this condition guarantees that gradient descent travels only in the column space of $X^\top X$.

```quote
Also, we suppose there exists some parameter ${\bm{A}}^{*}$, $\bm{W}^{*}$, s.t. [...] ${\bm{Y}}^{\top}={\bm{A}}^{*\top}\bm{W}^{*}\mathbf{X}$ [...] Note when $n\gg d$, the matrix $\mathbf{X}^{\top}\mathbf{X}$ cannot be full rank. This condition guarantees that Gradient Descent (GD) only travels in the column space of $\mathbf{X}^{\top}\mathbf{X}$ according to Lemma E.10 at Appendix E.
```

> [!notation]
> - $Y$ — the vector of the training labels, in $\mathbb{R}^{n}$.
> - $a^\star$ — the output layer weights of the parameter setting that realizes the labels.
> - $a$ — the output layer weight vector, in $\mathbb{R}^{m}$.
> - $W^\star$ — the hidden layer weights of the parameter setting that realizes the labels.
> - $\mathbf{X}$ — the data matrix as the source writes it: the training inputs as columns, the transpose of the wiki's $X$.

## Remarks

- The source states the condition alongside the number of samples being much greater than the rank in the setup of Theorem 3 (Appendix C.1) and of its informal Theorem 1 (Section 4.1): it supposes this and that the global minimum of the parameters that realize the labels exists.
- The source writes the output layer weights as `A` and the hidden layer weights as `W`; this note writes the output weight vector $a^\star$, as the wiki reserves `W` for the hidden weight matrix (see [[Two-layer linear network (definition)]]). The theorem's setup says the data has more samples than rank, while this note's statement says the number of samples is much larger than the input dimension; the source writes both. The rank condition is [[Mild overparameterization in the width|mild overparameterization in the width]]'s setup, where the rank of the data Gram matrix is declared.