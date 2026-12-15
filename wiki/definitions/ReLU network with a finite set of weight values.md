---
type: definition
kind: object
summary: A feed-forward ReLU network all of whose weights take values in a fixed finite alphabet of Λ levels, in the linear or the nonlinear quantization model.
axis: architecture
source: "[[ding2019universal]]"
locator: "Section 3"
review: draft
---

A **ReLU network with a finite set of weight values** is a feed-forward ReLU network whose weights all lie in a fixed finite set $\mathbb{A}\subseteq\mathbb{R}$ of cardinality $\Lambda\ge2$. In the linear quantization model the set is $\{-1,1/\Lambda,\dots,(\Lambda-1)/\Lambda\}$ with equally spaced positive levels; in the nonlinear quantization model the $\Lambda$ values may be chosen freely. Each weight is stored by its index into the alphabet, which takes $\log_2\Lambda$ bits.

```quote
We denote the finite number of distinct weight values as $\lambda$ ($\lambda\in\mathbb{Z}^{+}$ and $\lambda\geq 2$), for both linear quantization and nonlinear quantization. For linear quantization, without loss of generality, we assume the finite number of distinct weight values are given as $\{-1,\frac{1}{\lambda},\frac{2}{\lambda},\dots,\frac{\lambda-1}{\lambda}\}$, where $\{\frac{1}{\lambda},\frac{2}{\lambda},\dots,\frac{\lambda-1}{\lambda}\}$ are uniformly spaced (hence called “linear”) in $(0,1)$ and $-1$ is used to obtain the negative weight values. For nonlinear quantization, we assume the finite number of distinct weight values are not constrained to any specific values, i.e., they can take any values as needed. To store each weight, we only need $\log(\lambda)$ [...] bits to encode the index, i.e. the bit-width is $\log(\lambda)$.
```

> [!notation]
> - $\Lambda$ — the number of distinct weight values; the source writes it `\lambda`.
> - $\mathbb{A}$ — the finite set of weight values.

## Remarks

- The source defines ReLU networks in Section 3 and uses $\sigma$ for the activation; this wiki writes the activation $\varphi$ but the statements on the page name the rectified linear activation.
- Only the weights are restricted to the finite alphabet; the activations and arithmetic are exact real values in this model, as the source says explicitly in Section 2.
- A fixed finite alphabet with $\Lambda$ values is a weight-only quantization; it does not itself round intermediate activations.
