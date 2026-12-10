---
type: result
summary: The parity functions on the subsets of the coordinates form an orthonormal basis of the real-valued functions on the Boolean cube under the uniform inner product.
rigor: proved
kind: theorem
provenance: published
source: "[[odonnell2014analysis]]"
locator: "Theorem 1.5"
about: "[[Fourier analysis of Boolean functions]]"
uses: ["[[Fourier expansion on the Boolean cube]]"]
assumes: ["[[Uniform Boolean inputs]]"]
independent-of: [target, architecture, initialization, objective, algorithm, regime]
review: draft
---

For every input dimension $d$, the $2^{d}$ parity functions $\chi_{A}:\{-1,1\}^{d}\to\{-1,1\}$, for $A\subseteq[d]$, form an orthonormal basis of the vector space of functions $\{-1,1\}^{d}\to\mathbb{R}$ under the inner product

$$\langle f,g\rangle=\mathbb{E}_{x\sim\{-1,1\}^{d}}\bigl[f(x)g(x)\bigr].$$

That is, $\langle\chi_{A},\chi_{A'}\rangle=1$ when $A=A'$ and $\langle\chi_{A},\chi_{A'}\rangle=0$ when $A\neq A'$.

```quote
The $2^{n}$ parity functions $\chi_{S}:\{-1,1\}^{n}\to\{-1,1\}$ form an orthonormal basis for the vector space $V$ of functions $\{-1,1\}^{n}\to\mathbbm R$.
```

> [!notation]
> - $g$ — a real-valued function on the Boolean cube, the second argument of the inner product.

## Proof

The source proves the theorem from two facts (Facts 1.6 and 1.7): the product of two parity functions is the parity function on the symmetric difference of their sets, $\chi_{A}(x)\chi_{A'}(x)=\chi_{A\triangle A'}(x)$, and the mean of a nonempty parity function is zero, $\mathbb{E}[\chi_{A}(x)]=1$ when $A=\emptyset$ and $0$ otherwise. Hence $\langle\chi_{A},\chi_{A'}\rangle=\mathbb{E}[\chi_{A\triangle A'}(x)]$ is one when $A=A'$ and zero otherwise. The $2^{d}$ parity functions are therefore orthonormal, and since the space of real-valued functions on the $2^{d}$ points of the cube has dimension $2^{d}$, they are a basis.

## Remarks

- The source writes the input dimension as `n` and the two subsets as `S` and `T`; this wiki writes them $d$, $A$ and $A'$.
- Orthonormality is what makes the Fourier coefficients the coordinates of a function in this basis, and it is the step behind the coefficient formula and Parseval's identity.
