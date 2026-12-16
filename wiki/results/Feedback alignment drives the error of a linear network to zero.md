---
type: result
summary: In a one-hidden-layer linear network trained by feedback alignment from zero forward weights, the error converges to zero under a full-column-rank feedback matrix and standard normal inputs.
rigor: proved
kind: theorem
provenance: published
source: "[[lillicrap2014random]]"
locator: "Supplementary Information, Theorem 1"
assumes: ["[[Isotropic Gaussian covariates]]", "[[Zero initialization]]", "[[Squared loss]]", "[[Feedback alignment]]", "[[Feedback matrix satisfies the pseudoinverse condition]]", "[[Continuous-time limit of batch-averaged feedback alignment]]"]
models: ["[[Deep linear network]]"]
review: draft
---

Consider a one-hidden-layer linear network with hidden map $h = A x$ and output $y = W h$, trained to approximate a linear target $y^\star = T x$ under the [[Squared loss]]. Run [[Feedback alignment]] with a fixed random feedback matrix $F$ from [[Zero initialization]] of $W$ and $A$, on inputs satisfying [[Isotropic Gaussian covariates]], in the [[Continuous-time limit of batch-averaged feedback alignment|continuous-time limit of batch-averaged updates as the learning rate tends to zero]]. If $F$ satisfies the pseudoinverse condition of [[Feedback matrix satisfies the pseudoinverse condition]], then the error matrix $E = T - W A$ satisfies

$$\lim_{t\to\infty} E_t = 0.$$

> [!notation]
> - $A$ — the input-to-hidden weight matrix of the linear network.
> - $T$ — the linear target matrix, so that the desired output is $T x$.
> - $E$ — the error matrix $T - WA$ at time $t$, with $E_t$ its value during training.
> - $F$ — the fixed random feedback matrix; the source writes it as `B`.
> - $h$ — the hidden activation vector of the linear network.
> - $C$ — a constant symmetric matrix in the proof's identity relating the forward and feedback weights.
> - $V$ — the Lyapunov-like scalar quantity $\operatorname{tr}(F E E^{\top} F^{\top})$ used in the proof.

```quote
#### Theorem 1 .

Given the learning dynamics

$\displaystyle\dot{W}$
$\displaystyle=EA^{T}$

(19)

$\displaystyle\dot{A}$
$\displaystyle=BE,$

(20)

and assuming that the constant $C$ in equation 14 is zero and that the matrix $B$ satisfies

$\displaystyle B^{+}B=I$

(21)

then

$\displaystyle\lim_{t\to\infty}E=0.$

(22)

Some notes on the conditions of the theorem.
Here and throughout $B^{+}$ denotes denotes the Moore-Penrose pseudoinverse of $B$, hereafter referred to simply as the pseudoinverse.
The condition $B^{+}B=I$ holds when the columns of $B$ are linearly independent, and $B$ has at least as many rows as columns, i.e. $n_{o}\leq n_{h}$.
Note that if the elements of $B$ are choosen uniformly at random then the columns of $B$ will be linearly independent with probability 1.
The condition $C=0$ is met when $AA^{T}=BW+W^{T}B^{T}$.
While there are many initializations of $W$, $A$ and $B$ which satisfy this condition, the only way to ensure that the $C=0$ condition is satisfied for all possible $B$ is for $W$ and $A$ to be initialized as zero matrices.
```

## Proof

The source proves the theorem in its Supplementary Information and sketches the argument in the main text under "Why does feedback alignment work?". The key relation is $F W + W^{\top} F^{\top} = A A^{\top} + C$ for a constant symmetric matrix $C$, which is zero at the stated initialization. The proof takes $V = \operatorname{tr}(F E E^{\top} F^{\top})$ and applies Barbalat's lemma: $V$ is bounded below, its derivative is negative semi-definite, and its second derivative is finite, so the derivative tends to zero; with $F^{+}F=I$ this gives $E_t\to0$.

## Remarks

- The theorem concerns the continuous-time limit of gradient flow under the batch average of the squared error, with the learning rate tending to zero. It is not a statement about stochastic gradient descent at a finite learning rate or about nonlinear networks.
- The source notes that $F^{+}F=I$ holds with probability $1$ when the entries of $F$ are drawn uniformly at random and the number of hidden units is at least the number of output units.
- The source uses `B` for the feedback matrix, `W` for the output weights and `A` for the input-to-hidden weights; this note keeps the source's letters with $F$ in place of `B` because $B$ is the batch size in the wiki.
