---
type: definition
kind: object
summary: A function has a Kolmogorov-Arnold representation when it is a sum of outer univariate functions, each applied to a sum of inner univariate functions of the coordinates.
axis: architecture
review: draft
---

A function $f$ on a subset of $\mathbb{R}^d$ has a **Kolmogorov-Arnold representation** when there are univariate functions $\psi_{q,j} : \mathbb{R} \to \mathbb{R}$, for $q = 1, \dots, 2d+1$ and $j = 1, \dots, d$, and univariate functions $\Psi_q : \mathbb{R} \to \mathbb{R}$, such that

$$f(x) = \sum_{q=1}^{2d+1} \Psi_q\Bigl(\sum_{j=1}^{d} \psi_{q,j}(x_j)\Bigr)$$

for every $x = (x_1, \dots, x_d)$ in the domain. The $\psi_{q,j}$ are the **inner functions**, one for each pair of a term and a coordinate, and the $\Psi_q$ are the **outer functions**, one for each term.

The representation is a function class: it is what a network computes when every connection from coordinate $j$ to unit $q$ of a hidden layer of $2d+1$ units carries a univariate function $\psi_{q,j}$, unit $q$ sums the $d$ values, and the output is the sum of univariate functions $\Psi_q$ of the units. Counted as a Kolmogorov-Arnold network it has depth two and shape $[d, 2d+1, 1]$ ([[mukerjee2026approximation]], Remark 3.1); counted by units, with one unit for each univariate function, it is a network of two hidden layers, of $d(2d+1)$ and $2d+1$ units ([[ismailov2026addressing]], Remark 1). Its architecture is fixed by which univariate functions are allowed and not by their number.

> [!notation]
> - $\psi_{q,j}$ — the inner univariate function applied to coordinate $j$ in term $q$.
> - $q$ — an index over the terms of the representation, from $1$ to $2d+1$.
> - $\Psi_q$ — the outer univariate function of term $q$.

## Remarks

- The number of terms is $2d+1$ and the number of inner functions is $d(2d+1)$, which is what the representation theorem of [[Kolmogorov-Arnold representation theorem|Kolmogorov and Arnold]] fixes; a representation with fewer terms is not covered by it. Both numbers grow with the input dimension.
- The source of the theorem writes the inner functions `\varphi_{q,p}` and the outer ones `\psi_q`; this wiki writes $\psi_{q,j}$ and $\Psi_q$, because $\varphi$ is its symbol for the activation of a network.
- A *Kolmogorov-Arnold network* generalizes the class: it stacks layers of the same form and lets every layer have its own widths, so that the representation is the depth-two, shape $[d, 2d+1, 1]$ special case.
- The definition says nothing about how the functions are chosen or learned. Whether the inner functions may be taken independently of $f$, and how regular they can be, is a theorem about the class and not part of its definition.
