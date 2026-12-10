---
type: result
summary: Scaling the whole weight matrix of a layer-normalized layer by a positive factor and adding the same constant to every incoming weight leaves its output unchanged.
rigor: proved
kind: proposition
provenance: published
source: "[[ba2016layer]]"
locator: "Section 5.1, Eq. (6)"
assumes: ["[[Layer normalization (definition)]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
about: ["[[Normalization layers]]"]
review: draft
---

Let a layer have weight matrix $W \in \mathbb{R}^{m \times d}$ and input $x \in \mathbb{R}^d$, so that its summed inputs are $a = Wx$, and let the layer be normalized as in [[Layer normalization (definition)]]. For any factor $\delta > 0$ and any vector $c \in \mathbb{R}^d$, replace the weight matrix by $W'$ with entries

$$W'_{ij} = \delta\,W_{ij} + c_j .$$

Then the layer computes the same output with $W'$ as with $W$: the normalized summed inputs of unit $j$ are $\gamma_j(a_j-\mu)/s+\beta_j$ in both cases, where $\mu$ and $s$ are the mean and the standard deviation of the summed inputs.

```quote
Layer normalization, on the other hand, is not invariant to the individual scaling of the single weight vectors. Instead, layer normalization is invariant to scaling of the entire weight matrix and invariant to a shift to all of the incoming weights in the weight matrix. Let there be two sets of model parameters $\theta$, $\theta^{\prime}$ whose weight matrices $W$ and $W^{\prime}$ differ by a scaling factor $\delta$ and all of the incoming weights in $W^{\prime}$ are also shifted by a constant vector $\bm{\gamma}$, that is $W^{\prime}=\delta W+{\bf 1}{\bm{\gamma}}^{\top}$. Under layer normalization, the two models effectively compute the same output: [...]
```

> [!notation]
> - $\delta$ — the positive factor by which the weight matrix is scaled.
> - $c$ — the vector whose entries are added to the columns of the weight matrix: $c_j$ is added to every incoming weight of input $j$, which adds $c^\top x$ to every summed input.

## Proof

The new summed inputs are $a'_j = \delta a_j + c^\top x$ for every unit $j$: the matrix $W'$ scales every entry of $a$ by $\delta$ and adds the same scalar $c^\top x$ to each. Adding the same constant to every entry leaves the deviations from the mean multiplied by $\delta$, so the mean of the new inputs is $\delta\mu + c^\top x$ and their standard deviation is $\delta s$. Hence

$$\frac{a'_j-\mu'}{s'} = \frac{\delta(a_j-\mu)}{\delta s} = \frac{a_j-\mu}{s},$$

and the output is unchanged. The source derives the same identity in Eq. (6).

## Remarks

- The invariance is to a scaling of the whole weight matrix, not to a scaling of the weight vector of a single unit: the latter changes the relative sizes of the summed inputs and does change the output. The source states this contrast in the same paragraph.
- The result is an algebraic identity, not an optimization result: it says that these directions of parameter space do not change the function the layer computes, so the gradient along them is zero.
- The paper's Table 1 collects the invariances of batch normalization, weight normalization and layer normalization side by side. Batch normalization is invariant to the scaling of a single weight vector, which layer normalization is not.
