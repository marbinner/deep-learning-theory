---
type: result
kind: theorem
rigor: proved
summary: An odd target can have zero first derivative in every parameter and still produce one negative curvature direction for each unit whose activation derivative correlates with it.
assumes: ["[[Zero readout and hidden biases for an odd target]]"]
independent-of: [algorithm, regime]
architectures: ["[[Multilayer perceptron]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Critical points and saddle points]]", "[[Predicting the learned function from early training]]"]
review: draft
---

With [[Zero readout and hidden biases for an odd target]], the initial [[Population risk|population risk]] gradient vanishes. In the order readout, biases, incoming weights, the Hessian is

$$J=
\begin{pmatrix}
F&-D&0\\
-D&0&0\\
0&0&0
\end{pmatrix},
\quad h_j(x)=\frac{\varphi(z_j(x))}{\sqrt m},
\quad F=\mathbb E[h(x)h(x)^\top],$$

$$D=\operatorname{diag}\left(
\frac{\mathbb E[y\varphi'(z_j(x))]}{\sqrt m}
\right)_{j=1}^m.$$

There are exactly $\operatorname{rank}(D)$ negative eigenvalues with multiplicity. Thus the start is a [[Strict saddle|strict saddle]] of the population risk exactly when at least one diagonal entry of $D$ is nonzero. Population gradient descent from the exact start stays there.

> [!notation]
> - $J$ — population risk Hessian at the start.
> - $h$, $F$ — vector of scaled initial activations and its second moment matrix.
> - $D$ — diagonal matrix of scaled label correlations with the initial activation derivatives.

## Proof

The predictor vanishes at the start. By oddness of the conditional mean and input symmetry, $\mathbb E[y\varphi(z_j(x))]=c_0\mathbb E[y z_j(x)]/2=0$. This holds as an identity in the incoming weights. Thus every initial readout derivative of the risk vanishes, and its mixed derivatives with incoming weights vanish as well. The risk with zero readout is constant as a function of all hidden parameters. This accounts for the remaining first derivatives and the hidden by hidden block. Differentiating the squared loss twice in the readout gives $F$. Differentiating once in a readout weight and once in its bias gives the negative label correlation displayed above.

For displacements $u$ of the readout and $v$ of the biases the quadratic form is $u^\top F u-2u^\top Dv$. Restricting $u$ to the null space of $D$ makes it nonnegative on a subspace of codimension $\operatorname{rank}(D)$, with incoming weights unrestricted. Conversely take $u$ in the range of $D$, $v=s Du$ and incoming displacement zero. For a sufficiently large fixed $s>0$ the form is strictly negative for all nonzero such $u$, since $D$ is bounded below in norm on its range. These two dimension bounds give the exact count. ∎

> [!notation]
> - $u$, $v$, $s$ — readout and bias displacements and a positive multiplier.

## Remarks

This gives a mechanism for starting to fit a target while the exact population gradient at initialization contains no signal. It does not determine which perturbations excite a negative direction. A finite sample can do so, as in [[Finite samples start feature learning at a population saddle]].
