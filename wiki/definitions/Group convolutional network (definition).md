---
type: definition
kind: object
axis: architecture
summary: A network whose layers are indexed by quotient spaces of a compact group and whose linear layers convolve the lifts of the activation and of a filter to the group.
source: "[[kondor2018generalization]]"
locator: "Definition 5"
review: draft
---

Let $G$ be a compact group, and for each layer $\ell$ let $A_\ell$ be a subgroup of $G$ and let the layer be indexed by the quotient space $G/A_\ell$. A **$G$-convolutional network** is a feed-forward network in which the linear map of layer $\ell$ is the generalized convolution of the source,
$$(\Phi * \chi_\ell)(u) = \sum_{h \in G} \Phi(uh^{-1})\,\chi_\ell(h),$$
where $\Phi$ is the activation of the previous layer lifted to a function on $G$, constant on each coset of $A_{\ell-1}$, and $\chi_\ell$ is the filter of the layer, a function on the double cosets $A_{\ell-1}\backslash G/A_\ell$ lifted to $G$; a pointwise nonlinearity follows.

```quote
Let $G$ be a compact group and $\mathcal{N}$ an $L+1$ layer feed-forward network in which the $i$’th index set is $G/H_{i}$ for some subgroup $H_{i}$ of $G$. We say that $\mathcal{N}$ is a $G$--convolutional neural network (or $\mathbf{G}$-CNN for short) if each of the linear maps $\phi_{1},\ldots,\phi_{L}$ in $\mathcal{N}$ is a generalized convolution (see Definition 4) of the form $$\phi_{\ell}(f_{\ell-1})=f_{\ell-1}\ast\chi_{\ell}$$ with some filter $\chi_{\ell}\in L_{V_{\ell-1}\times V_{\ell}}(H_{\ell-1}\backslash G/H_{\ell})$.
```

> [!notation]
> - $A_\ell$ — the subgroup of $G$ by which layer $\ell$ is quotiented; the source writes it `H_i`.
> - $u$ — an element of the group $G$, at which the convolved feature map is evaluated.
> - $h$ — an element of the group $G$, the summation variable of the convolution.
> - $\chi_\ell$ — the filter of layer $\ell$: a function on the double cosets of the subgroups, lifted to the group and shared by every position of the layer.
> - $G$ — the group whose action is respected.
> - $\Phi$ — a feature map: the activation of a layer, as a function on the index set of that layer.

## Remarks

- The formula is Definition 4 of [[kondor2018generalization]], with the activation and the filter lifted to the group. When $A_{\ell-1}$ and $A_\ell$ are both trivial, the lifts are the functions themselves and the layer is the convolution of two functions on the group, which is written with a filter on the group.
- The same filter is used at every point of the index set, which is where the parameter saving of a convolutional network comes from: the layer has as many free numbers as the filter, and not as many as a dense linear map.
- The group need not be abelian, and the convolution is then not commutative; [[cohen2016group]] says the same of its correlation, and relates the two orders by the involution of the filter (Eq. (13)).
- A convolutional network in the usual sense is the case of the translation group of the plane with $A_\ell$ trivial, except that this group is not compact; the source notes that the plane is not compact and handles it as one of a few exceptional non-compact groups, with small modifications.
