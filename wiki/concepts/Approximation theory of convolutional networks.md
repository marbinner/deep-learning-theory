---
type: concept
summary: "Approximation rates of convolutional networks and the functions they represent efficiently."
home: "[[Expressivity]]"
prerequisites: ["[[Universal approximation theorem]]", "[[Approximation rates]]"]
frameworks: ["[[Approximation theory]]"]
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A convolutional network with zero padding and a weight constraint approximates a Hölder target on the cube at the rate of depth to the minus smoothness over the dimension, the same exponent a fully connected network reaches in the number of parameters; a purely convolutional network is universal in depth; and approximation by a translation-equivariant convolutional network is equivalent to approximation by a fully connected network of twice the parameters.

**Approximation theory of convolutional networks** asks how well the architecture of the vision models — layers of convolution over the spatial positions of a tensor, one kernel shared by every position — approximates a function of several variables, and how its size must grow as the accuracy rises. It is the convolutional counterpart of [[Approximation rates]], which answers the same question for fully connected networks, and it sits where the expressivity of an architecture meets the cost of its parameters. Three answers are known, each from one paper. A deep zero-padded convolutional network with max pooling reaches the approximation rate of deep fully connected networks of fixed width, at linearly many free parameters ([[lin2023optimal]], Theorem 2.1). A zero-padded convolutional network with a weight constraint reaches the slow rate $L^{-\alpha/d}$ of a smooth target of smoothness $\alpha$, with the dimension in the exponent as for fully connected networks ([[yang2024rates]], Theorem 1). And the two architectures are equivalent for translation-equivariant targets: a fully connected network approximating the first component of such a target turns into a convolutional network of at most twice the parameters, and back ([[petersen2020equivalence]], Theorem 1.1 and Theorem 4.1). What is not known is the case above the smoothness the proofs cover, and what the convolution structure buys on targets that are not translation equivariant.

## Intuition

A convolutional network shares one kernel across the positions of a grid, so it reads a window of positions with the same coefficients everywhere. This sharing is what makes the architecture cheap in parameters — one kernel, however large the image — and it is also what limits what it can represent: a network built only of convolutions with periodic boundaries is translation equivariant, and cannot represent a map that moves differently at different positions ([[petersen2020equivalence]], Section 1.1).

The approximation theory of the architecture therefore has two halves, and the three known results sit in them. The first half is the *cost* half: how fast the uniform error of the best network of the class falls as the depth grows, for a target of a given smoothness. The answer is the same exponent as for fully connected networks, $L^{-\alpha/d}$ in the depth $L$ for a target of smoothness $\alpha$ in dimension $d$ ([[yang2024rates]], Theorem 1), or $(L^2/\log L)^{-r/d}$ in the number of parameters for the deep class with max pooling ([[lin2023optimal]], Theorem 2.1): both exponents carry the input dimension, as the fully connected Sobolev rate does ([[Approximation rates]]). The second half is the *structure* half: which targets the architecture can represent at all. Here the convolution structure is decisive. A purely convolutional network with zero padding is universal in depth: it approximates every continuous function on a compact set as the depth grows ([[zhou2018universality]], Theorem A), even though every finite network of the class is a linear map on the flattened input composed with pointwise nonlinearities. And for translation-equivariant targets the architecture is exactly as strong as a fully connected network of twice the parameters ([[petersen2020equivalence]], Theorem 1.1 and Theorem 4.1): the two architectures have equivalent approximation rates, so every bound proved for one holds for the other.

What the two halves leave open is where the convolution structure pays. On smooth targets the exponent is the same as for fully connected networks; on translation-equivariant targets the two architectures are equivalent. What the architecture buys on structured data — locality and weight sharing — is a learning question rather than an approximation one, and [[Inductive bias of convolution]] is where the wiki keeps it.

## The smallest model that shows it

The smallest setting in which the rate is computed is one derivative on the square: a Lipschitz target on $[0,1]^2$, with filter size $s = 2$. A one-side zero-padded convolution of filter size $2$ doubles the width of its input at every layer, so a depth-$L$ network of filter size $2$ reads a window of $2^L$ positions; the source's Lemma 2 implements one shallow ReLU unit by a convolutional network of depth $L_0 = \lceil (d-1)/(s-1) \rceil$ and three channels, and Lemma 3 assembles a shallow network of $N$ units into a convolutional network of six channels and depth $NL_0$ ([[yang2024rates]], Lemmas 2 and 3). On the square with $s = 2$ one has $L_0 = 1$, so a shallow network of $N$ units becomes a convolutional network of six channels and depth $N$, with the weight bound $3^{2}NM$: the implementation is exact, and the rate $L^{-\alpha/d}$ is read off the shallow-network bound of the source's reference [37]. The same construction in $d$ dimensions shows where the dimension enters: the depth $L_0 = \lceil (d-1)/(s-1) \rceil$ one shallow unit needs grows with $d$, and the weight bound $3^{L_0+1}NM$ grows exponentially in it, which is why the theorem's weight bound $M \gtrsim L^{(3d+3-2\alpha)/(2d)}$ carries $d$ in its exponent.

The structure half has a smaller model still: the transference of [[petersen2020equivalence]] at $\varepsilon = 0$ and $p = \infty$, which says that a fully connected network computing the first component of a translation-equivariant map exactly turns into a convolutional network computing the whole map exactly, with at most twice the weights. The construction replaces every neuron by a channel carrying its value at every position of the grid, so the map is represented at every position by the same computation — which is what translation equivariance means.

## Formal statement

The setting is a target on the cube $[0,1]^d$, approximated by a convolutional network, with the error measured uniformly over the cube. The first result is the approximation rate of the constrained class: for smoothness below $(d+3)/2$, depth $L \ge \lceil (d-1)/(s-1) \rceil$ and weight bound $M \gtrsim L^{(3d+3-2\alpha)/(2d)}$, the uniform error of the best network of the class is at most $L^{-\alpha/d}$ ([[yang2024rates]], Theorem 1).

![[A convolutional network with one-side zero padding and a weight constraint approximates a Holder target at the rate of depth to the minus smoothness over the dimension]]

The rate follows from an exact implementation of shallow networks by convolutional networks, which is the lemma below it: every shallow ReLU network of $N$ units and weight bound $M$ is computed exactly by a convolutional network of six channels and depth $NL_0$ with weight bound $3^{L_0+1}NM$ ([[yang2024rates]], Lemma 3).

![[A zero-padded convolutional network implements every shallow ReLU network]]

The second result is the deep class with max pooling, whose number of free parameters grows linearly in the depth: the distance between the truncated smooth class and the truncated network class is between $C_1 (L\log L)^{-2r/d}$ and $C_2 (L/\log L)^{-2r/d}$, so the rate in the number of parameters is $(L^2/\log L)^{-r/d}$, which beats the shallow rate and the rate of the constrained class above ([[lin2023optimal]], Theorem 2.1).

![[A deep convolutional network with zero padding and max pooling approximates a Holder target at the rate of depth squared over log depth to the minus two smoothness over the dimension]]

The third result is the learning counterpart of the second: empirical risk minimization over the truncated class reaches the minimax rate of the smooth class up to logarithmic factors ([[lin2023optimal]], Theorem 3.1 and Corollary 3.2).

![[Empirical risk minimization over a zero-padded convolutional network with max pooling reaches the minimax rate of a Holder class up to logarithmic factors]]

The fourth result is the regression counterpart of the first: least squares over the constrained class, with the depth and the weight bound chosen as powers of the sample size over its logarithm cubed, attains the minimax rate of the Hölder ball up to a logarithmic factor ([[yang2024rates]], Theorem 8).

![[Least squares over a zero-padded convolutional network attains the minimax rate of a Holder ball]]

The fifth result is the universality of the purely convolutional class: for any compact set and any continuous target on it, there are filter masks, biases and a function of the hypothesis space of depth $J$ whose uniform error tends to zero as $J \to \infty$ ([[zhou2018universality]], Theorem A).

![[A purely convolutional network with zero padding is universal in depth]]

The sixth result is the equivalence of the two architectures for translation-equivariant targets: a fully connected network approximating the first component of such a target turns into a convolutional network of at most twice the parameters, and back, so the two have equivalent approximation rates ([[petersen2020equivalence]], Theorem 1.1 and Theorem 4.1).

![[Approximation by a translation-equivariant convolutional network is equivalent to approximation by a fully connected network of twice the parameters]]

## Evidence and limits

The three rate results agree in what they do not say: none of them beats the dimension in the exponent for a smooth target. The constrained class of [[yang2024rates]] reaches $L^{-\alpha/d}$, the same exponent in the depth as the fully connected Sobolev rate [[Approximation rates]] gives in the number of parameters, and the deep class of [[lin2023optimal]] reaches $(L^2/\log L)^{-r/d}$, which is better but still carries the dimension. The source of the first says why: under a weight constraint one can only get the slow rate, while unconstrained networks reach super-convergence rates by bit extraction ([[yang2024rates]], Section 2.1). The constraint is what makes the covering-number estimate sharp, and it is also what caps the rate.

The smoothness restriction is a restriction of the proofs, not of the architecture. The rate $L^{-\alpha/d}$ of [[yang2024rates]] covers $\alpha < (d+3)/2$, and the source says the restriction comes from the shallow-network bound the proof uses, not from the convolutional architecture, and that the case above it is open (Remark 4 and Section 5). The deep class of [[lin2023optimal]] covers every smoothness $r > 0$, but its two bounds differ by one power of $\log L$, so the rate is optimal only up to a logarithmic factor, and the gap is not settled.

The universality result of [[zhou2018universality]] is a limit statement with no rate: it says the error tends to zero as the depth grows, and bounds neither the depth at which a given accuracy is reached nor the weights that reach it. The source notes that the hypothesis space is the linear span of the final-layer features, so the readout is fitted while the convolutions are the weights, and that pooling and fully connected layers are left out on purpose (Section "Discussion"). Its companion Theorem B gives a rate for Sobolev targets, $c \lVert F \rVert \sqrt{\log J}\, J^{-1/2 - 1/d}$, but needs an integer smoothness index $r > 2 + d/2$ and the domain inside $[-1,1]^d$.

The equivalence of [[petersen2020equivalence]] is for periodic convolutions without pooling and without zero padding, because both destroy translation equivariance (Section 1.3); the transference is stated for maps on a finite grid with periodic boundaries, and the networks of the other results on this page use zero padding on a cube, a setting the source does not treat. Its bounds are up to multiplicative constants that depend on the size of the group and on the exponent $p$ — an equivalence of rates, not of constants — and its optimality statement holds only under an encodability assumption on the weights that the paper does not state in detail (Remark after Proposition 4.3).

All six results are about the existence of weights: they say a setting of the weights approximates the target, and none says that training finds one. The learning results — the empirical risk minimization of [[lin2023optimal]] and the least squares of [[yang2024rates]] — are about the best estimator over the fixed class, not about an optimizer reaching it. The targets are all functions on the cube or on a compact set with no structure assumed beyond smoothness or equivariance; what the architecture buys on structured data is a learning statement that the approximation theory does not address, and [[Inductive bias of convolution]] is where the wiki keeps it.

## Relation to other ideas

- [[Approximation rates]] is the fully connected counterpart of this page: the same question — how the error falls with the size — for the architecture without weight sharing. The rates on this page carry the dimension in the exponent, as the Sobolev rates of that page do, and the equivalence of [[petersen2020equivalence]] says the two architectures have the same rates for translation-equivariant targets.
- [[Universal approximation theorem]] is the qualitative statement this page makes quantitative for the convolutional architecture: [[A purely convolutional network with zero padding is universal in depth]] is the universality of the purely convolutional class, and [[A convnet without pooling approximates a map if and only if the map is translation equivariant]] and [[A fully convolutional network with zero padding is universal at depth two, three or d minus one]] are the universality results for the other convolutional classes.
- [[Convolutional networks]] is the architecture this page studies: its structure, what it assumes, and the empirical results measured on it. This page collects its approximation theory.
- [[Curse of dimensionality]] is the phenomenon the rates measure: the exponent $L^{-\alpha/d}$ and $(L^2/\log L)^{-r/d}$ both carry the dimension, so the convolutional architecture does not escape it for smooth targets. The dimension-free rates of the Barron space are a target class the sources on this page do not consider.
- [[Equivariant networks]] is the wider setting of the equivalence result: a translation-equivariant target is one that the architecture's structure encodes, and [[A network is equivariant if and only if its linear layers are group convolutions]] says the structure is exactly the equivariance.
- [[Inductive bias of convolution]] is where the wiki keeps what the architecture's locality and weight sharing buy on structured data — a learning question the approximation theory on this page does not address; the approximation theory here is deliberately blind to such structure, assuming only smoothness or equivariance of the target.