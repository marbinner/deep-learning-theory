---
type: paper
title: "Approximation theory of the MLP model in neural networks"
authors: [Allan Pinkus]
year: 1999
venue: "Acta Numerica 8, 143–195"
doi: "10.1017/S0962492900002919"
summary: "A survey of what networks with one or two hidden layers can approximate, with a proof that a continuous activation that is not a polynomial fits any values at finitely many points with one hidden unit for each point."
review: draft
---

## What it shows

The survey treats networks with one hidden layer: weighted sums of functions $x\mapsto\varphi(w^\top x+\beta)$ of an input $x\in\mathbb{R}^d$. It asks which activations $\varphi$ make them able to approximate and to interpolate, and how many units this takes.

- **Fitting finitely many points (Theorem 5.1).** Let $\varphi$ be continuous and not a polynomial. For any $n$ distinct points $x_1,\dots,x_n$ and any real values $y_1,\dots,y_n$, there are $n$ hidden units and output weights $a_1,\dots,a_n$ with

$$\sum_{j=1}^na_j\,\varphi(w_j^\top x_i+\beta_j)=y_i\qquad\text{for } i=1,\dots,n .$$

If $\varphi$ is also not mean-periodic, the weight vectors $w_j$ can have length one.

- **Linear independence (proof of Theorem 5.1).** Choose a direction in which the points have $n$ different projections $z_1,\dots,z_n$. The proof shows that the $n$ functions $(s,\beta)\mapsto\varphi(sz_i+\beta)$ of a scale and a bias are linearly independent. So no combination of the values at the points, with coefficients that are not all zero, vanishes for all weights and biases. Hence there are $n$ units for which the $n\times n$ matrix with the entries $\varphi(w_j^\top x_i+\beta_j)$ is invertible.
- **The idea of the proof.** A combination that always vanishes would be a measure on finitely many points that gives zero for every function $z\mapsto\varphi(sz+\beta)$. This contradicts the fact that sums of these functions approximate every continuous function on the line, uniformly on bounded intervals (Proposition 3.7).
- **Approximation (Theorem 3.1).** For a continuous $\varphi$, networks with one hidden layer approximate every continuous function, uniformly on compact sets, if and only if $\varphi$ is not a polynomial. The survey builds its proof on [[leshno1993]] and on Schwartz (1944).
- **Small weights (Corollary 3.5, for $d=1$).** If $\varphi$ is infinitely differentiable and not a polynomial on an open interval, scales from any set that contains a sequence tending to zero, together with biases from this interval, are enough. The proof is that differences of $\varphi(sz+\beta)$ in $s$ at $s=0$ give the powers of $z$.
- **Derivatives too (Theorem 4.1).** If $\varphi$ has continuous derivatives up to some order and is not a polynomial, the networks approximate every function together with its derivatives up to this order, uniformly on compact sets. The proof writes a polynomial as a sum of polynomials in $u\cdot x$ for finitely many vectors $u$, which is possible because the powers $(u\cdot x)^k$ span all homogeneous polynomials of degree $k$. The survey names Hornik, Stinchcombe and White (1990), Hornik (1991), Itô (1993) and Li (1996) as earlier sources.
- **When mean-periodic is excluded (Proposition 3.12, quoted from Schwartz 1947).** A continuous $\varphi$ that is not constant is not mean-periodic if it is bounded and has a limit at plus or minus infinity.

> [!notation]
> - $\beta$ — the bias of a hidden unit. The survey writes `-θ` for it.
> - $a_j$ — the output weight of unit $j$.
> - $s$ — a real number that scales the weight vector.
> - $u$ — a vector in the space of the inputs.
> - $z$ — a point of the real line. $z_i$ is the projection of $x_i$ on the chosen direction.

A continuous function on the line is mean-periodic if the sums of its translates do not approximate every continuous function, uniformly on bounded intervals.

## Limits

- Theorem 5.1 says that suitable weights and biases exist. It does not say that random ones or almost all of them work, how large the output weights are, or how close the matrix is to a singular one.
- All these results use a free bias for each unit.
- The activation is continuous. For a step function the survey's Theorem 5.1 says nothing.
- For a polynomial activation the functions of the units span only the polynomials up to its degree, and it depends on the points whether they can be fitted (Section 5).
- Fitting values at points is not learning. The survey has no statement about training or about new inputs.
- The survey names earlier work on this question: Sartori and Antsaklis (1991), Itô (1996), Itô and Saito (1996), and Huang and Babri (1998). They were not read for this note.

Read for this note: the copy with the journal's page numbers on the author's page at the Technion, Sections 3 and 5 with the proofs of Proposition 3.7 and Theorem 5.1, and Theorem 4.1 with its proof. The rest of Section 4 and Sections 6 and 7 were not studied and are not described here.
