---
type: result
summary: "For every piecewise linear network with p parameters and L layers, the VC dimension is at most a constant times p L log p."
rigor: proved
kind: theorem
provenance: published
source: "[[bartlett2019nearly]]"
locator: "Theorem 6 and Equation (2)"
assumes: ["[[Piecewise linear network (definition)]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
quantity: ["[[VC dimension (definition)]]"]
models: []
architectures: []
review: draft
---

Let $\mathcal{F}$ be the class of functions computed by a [[Piecewise linear network (definition)|piecewise linear network]] with $p$ parameters and $L$ layers. Then there is a universal constant $C$ such that

$$\operatorname{VCdim}(\mathcal{F}) \le C \, p \, L \log p ,$$

where $C$ depends on the number of pieces of the activation but not on $p$, $L$ or the widths of the layers.

> [!notation]
> - $C$ — a universal constant, independent of the size of the network.

```quote
To compare our upper and lower bounds, let $d(W,L)$ denote the largest VC-dimension of a piecewise linear network with $W$ parameters and $L$ layers. Theorems 6 and 3 imply there exist constants $c,C$ such that

$$c\cdot WL\log(W/L)~\leq~d(W,L)~\leq~C\cdot WL\log W\>.$$

For neural networks arising in practice it would certainly be the case that $L$ is significantly smaller than $W^{0.99}$, in which case our results determine the asymptotic bound $d(W,L)=\Theta(WL\log W)$.
```

## Proof

In the source, Theorem 6, proved in Section 4. The proof partitions the parameter space layer by layer into regions on which each unit's input is a fixed polynomial of bounded degree, bounds the number of sign patterns in each region by a bound for polynomials (Lemma 15), and multiplies the numbers over the layers. The form stated above is Equation (2) of Section 1.1, which applies Theorem 6 to a piecewise linear activation and uses that the effective depth $\bar L$ is at most $L$.

## Remarks

- The source writes the number of parameters as `W`, the number of computation units as `U` and the number of layers as `L`; here they are $p$, $U$ and $L$, because $p$ is the number of trainable parameters throughout the wiki and $W$ is a weight matrix.
- Theorem 6 bounds the growth function by a product over the layers; for a piecewise linear activation the VC dimension is of order the effective depth times the number of parameters times the logarithm of the number of units. The effective depth is the average of the numbers of parameters up to each layer. Since it is at most $L$ and the number of units is at most the number of parameters, this is $O(p L \log p)$.
- The bound is worst case over architectures with the given number of parameters and layers. It says nothing about the networks that a particular training algorithm reaches, and nothing about the data.