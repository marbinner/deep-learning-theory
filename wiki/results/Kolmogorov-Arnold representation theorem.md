---
type: result
summary: Every continuous function on the unit cube is exactly a sum of 2d+1 continuous outer functions of sums of continuous inner functions, and the inner functions can be chosen independently of the function.
rigor: proved
kind: theorem
provenance: published
source: "[[mukerjee2026approximation]]"
locator: "Theorem 3.1"
assumes: ["[[Continuous target on a compact set]]"]
uses: ["[[Kolmogorov-Arnold representation (definition)]]"]
independent-of: [data, initialization, objective, algorithm, regime]
shows: ["[[Exact representation by univariate functions]]"]
about: ["[[Kolmogorov-Arnold representation]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let the target $f$ be [[Continuous target on a compact set|continuous on the compact set]] $[0,1]^d$. Then there are continuous univariate functions $\psi_{q,j} : \mathbb{R} \to \mathbb{R}$ for $q = 1, \dots, 2d+1$ and $j = 1, \dots, d$, and continuous univariate functions $\Psi_q : \mathbb{R} \to \mathbb{R}$, such that

$$f(x) = \sum_{q=1}^{2d+1} \Psi_q\Bigl(\sum_{j=1}^{d} \psi_{q,j}(x_j)\Bigr)$$

for every $x = (x_1, \dots, x_d) \in [0,1]^d$. The inner functions $\psi_{q,j}$ can be chosen independently of $f$; the outer functions $\Psi_q$ depend on $f$. The representation is therefore an [[Exact representation by univariate functions|exact representation by univariate functions]] of the continuous functions on the cube.

```quote
Theorem 3.1 (Kolmogorov–Arnold Representation Theorem) . Let $f\in C([0,1]^{d})$. Then there exist continuous univariate functions

$$\varphi_{q,p}:\mathbb{R}\to\mathbb{R},\qquad\psi_{q}:\mathbb{R}\to\mathbb{R},$$

for $q=1,\dots,2d+1$ and $p=1,\dots,d$, such that for all $\mathbf{x}=(x_{1},\dots,x_{d})\in[0,1]^{d}$,

$$f(\mathbf{x})=\sum_{q=1}^{2d+1}\psi_{q}\!\left(\sum_{p=1}^{d}\varphi_{q,p}(x_{p})\right).$$

(5)

Moreover, the inner functions $\varphi_{q,p}$ can be chosen independently of $f$,
while the outer functions $\psi_{q}$ depend on $f$.
```

## Proof

The theorem is the classical result of Kolmogorov and Arnold; the survey states it and does not prove it, referring to the historical sequence of Kolmogorov and Arnold and, for a full account, to the survey of Morris ([[mukerjee2026approximation]], Section 3.1). [[ismailov2026addressing]] states the same theorem in Remark 1, citing Kolmogorov, and does not prove it either; the rest of that remark uses the theorem, without reproving it, to build the extensions it constructs.

## Remarks

- The survey's inner functions are written `\varphi_{q,p}` and its outer ones `\psi_q`. This note writes them $\psi_{q,p}$ and $\Psi_q$, because $\varphi$ is the wiki's symbol for a network activation, as [[Kolmogorov-Arnold representation (definition)]] says.
- The unit cube is the domain the survey states. [[ismailov2026addressing]] notes in Remark 1 that the theorem holds for continuous functions on compact subsets of $\mathbb{R}^d$: a continuous function on a compact set extends to a continuous function on a closed cube containing it, and the theorem applies to the extension (Remark 1).
- The theorem is not an approximation theorem. It gives the exact function, with $2d+1$ terms and $d(2d+1)$ inner functions fixed by the dimension alone, and only the $2d+1$ outer functions are chosen for the given target; the inner functions are independent of it. It says nothing about the number of parameters needed to approximate a target to an accuracy, which is what [[Universal approximation theorem]] bounds.
- The inner functions may be taken independently of $f$, so the representation fixes $d(2d+1)$ inner functions once and for all and leaves only the $2d+1$ outer functions to depend on the target. The next result strengthens this to a single outer function.
