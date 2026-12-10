---
type: concept
summary: Hierarchical targets whose monomials can be ordered so that each adds a few new coordinates, and how that order sets the time SGD needs to learn them.
home: "[[Feature learning]]"
prerequisites: ["[[Two-layer network]]", "[[Information exponent]]"]
models: ["[[Two-layer network]]"]
status: partial
review: draft
---

> [!claim]
> A target has the staircase property when its non-zero monomials can be ordered so that each adds one new coordinate, and the leap complexity counts how many a monomial may add; in the settings where this is proved, the order lets a two-layer network learn the target one step at a time, from $O(d)$ samples for leap $1$ to a number of online-SGD steps of order $d^{k-1}$ for a leap-$k$ nested target with $k \ge 2$.

The **staircase property** is a property of a target function, read off its expansion in Hermite polynomials for Gaussian inputs or Walsh functions for Boolean inputs: the non-zero terms can be ordered so that each term adds a bounded number of coordinates to those the earlier terms already use. A target whose terms can be ordered so that each adds at most one coordinate satisfies the merged-staircase property; the vanilla staircase $z_1 + z_1 z_2 + \dots + z_1 \cdots z_P$ is the nested-chain example. The general measure is the **leap complexity** of Abbe, Boix-Adserà and Misiakiewicz, the largest number of new coordinates that one term adds, minimized over the orderings of the terms ([[abbe2023leap]]). The property matters because it separates targets that are statistically alike. The paper's two degree-four Boolean examples, the vanilla staircase $z_1 + z_1z_2 + z_1z_2z_3 + z_1z_2z_3z_4$ and the monomial $z_1z_2z_3z_4$, depend on the same four coordinates, and the paper says the two function classes have similar approximation and statistical complexity but different computational complexity ([[abbe2023leap]], Section 1). Abbe, Boix-Adserà and Misiakiewicz prove that a two-layer network in the mean-field regime learns a sparse Boolean target from $O(d)$ samples if and only if its terms form a merged staircase, with sufficiency holding almost surely over the target's coefficients ([[abbe2022merged]]), and prove a version of the leap-$k$ picture for Gaussian inputs with a modified online algorithm ([[abbe2023leap]]).

## Intuition

The gradient of a randomly initialized network has only a weak correlation with a monomial of degree $k$ until the network's weights point at all $k$ of its coordinates. The paper explains the scale: at initialization the gradient has correlation of order $d^{-(k-1)/2}$ with a degree-$k$ monomial inside its support and $d^{-(k+1)/2}$ outside it, and a monomial of degree $k$ has to be picked up all at once, which takes about $d^{k-1}$ steps ([[abbe2023leap]], Section 1). A staircase gives the gradient a ladder. The lowest monomial has degree one, so its coordinate is found in about $d$ steps; once it is found, the next coordinate becomes easier to learn through the next monomial, and so on. The paper calls the result an adaptive curriculum: SGD picks up the low-level features first, and picking them up makes the higher-level features easier to learn ([[abbe2023leap]], Section 1.2).

The same picture reads from the other side: the target has a **saddle-to-saddle** dynamic, in which plateaus of the learning curve correspond to the leaps, and each plateau ends when the next set of coordinates is found and the loss drops again ([[abbe2023leap]], Section 1.2). What the staircase controls is the number of steps: the paper predicts that a target of leap $k$ is learned in $\tilde\Theta(d^{\max(k-1,1)})$ online-SGD steps, of order $d$ for the staircase and $d^3$ for the degree-four monomial ([[abbe2023leap]], Section 1).

## The smallest model that shows it

Take Boolean inputs uniform on the hypercube and one of the two degree-$4$ targets of [[abbe2023leap]]:
$$g_1(z) = z_1 + z_1 z_2 + z_1 z_2 z_3 + z_1 z_2 z_3 z_4, \qquad g_2(z) = z_1 z_2 z_3 z_4 .$$

The first is a vanilla staircase of leap $1$; the second is a single monomial whose leap is its degree, $4$, because its one term adds all four coordinates at once. Both depend on four of the $d$ coordinates, and the paper says the two classes have similar statistical complexity but different computational complexity: the class of staircases has correlational statistical query dimension $\Theta(d)$ against $\Theta(d^4)$ for the class of monomials ([[abbe2023leap]], Section 1). The first is a merged staircase and so is the target of the mean-field theorem; the second is a monomial, and the paper's Figure 1 shows the ladder in a longer staircase, where the loss falls first as $z_1$ is found in about $d$ steps, then again as $z_1 \cdots z_5$ is found in about $d^3$ steps, then again at the next leaps ([[abbe2023leap]], Figure 1).

The two halves are proved in different settings, which is worth keeping apart. The Boolean result is for batch SGD in the mean-field regime and gives a sample complexity: $O(d)$ samples suffice for a merged staircase, and no target outside the class is strongly learnable from $O(d)$ samples in that regime ([[abbe2022merged]]). The leap-$k$ result is for online SGD, layerwise and with a projection, and gives a number of steps of order $d^{k-1}$ for a nested sum of monomials whose leaps are at least two ([[abbe2023leap]]). Both are stated for two-layer networks on synthetic targets.

## Formal statement

The order of the monomials is made into a number by the leap complexity ([[abbe2023leap]], Definition 1).

![[Leap complexity]]

In the Boolean case the leap-$1$ property has a name, the merged staircase, and a theorem of [[abbe2022merged]] characterizes it up to a measure-zero set of targets: the property is necessary and nearly sufficient.

![[Sparse Boolean target with a merged staircase]]

![[Batch SGD in the mean-field regime learns exactly the merged-staircase targets]]

The Gaussian version replaces the mean-field characterization by a sequential alignment of the first-layer weights followed by a fit of the second layer ([[abbe2023leap]]).

![[Layerwise online SGD aligns the first layer of a two-layer network with a leap-staircase target's support]]

![[Layerwise online SGD learns a multilinear leap-staircase target in the time set by its largest leap]]

## Evidence and limits

The evidence for the staircase picture is a theorem in one regime and a family of experiments and lower bounds around it. On the Boolean side the merged-staircase property is necessary and nearly sufficient for learnability from $O(d)$ samples by batch SGD in the mean-field regime ([[abbe2022merged]]). "Nearly" is load-bearing: sufficiency holds almost surely over a random choice of the target's non-zero Fourier coefficients, and a measure-zero set of symmetric merged-staircase targets has degenerate dynamics and is not learnable; the paper's examples show that this exclusion cannot be removed ([[abbe2022merged]]). The mean-field theorem is stated for batch SGD in the mean-field regime, with the width bounded between a constant and $\exp(d)$, rather than online SGD, and the Boolean inputs are uniform on the hypercube rather than Gaussian.

On the Gaussian side the theorem is for a nested sum of monomials, a layerwise algorithm whose first layer is projected, and a number of relevant coordinates that stays bounded as the dimension grows ([[abbe2023leap]]). The paper says the saddle-to-saddle behaviour is proved only when the leaps increase as training proceeds, and leaves the case of decreasing leaps open ([[abbe2023leap]], Section 1.2). The general statement, for a fully connected network with polynomially many edges trained by vanilla online SGD, is Conjecture 1 of the paper, not a theorem. The paper reports experiments with both layers trained together and no projection in which the saddle-to-saddle behaviour appears ([[abbe2023leap]], Figure 1 and Appendix A), but an experiment is not the proof of the conjecture.

The lower bounds place the leap on the computational side. Any linear method needs of order $d^D$ samples for a degree-$D$ target, while the leap replaces the degree in the complexity of correlational statistical queries: at least of order $d^{\mathrm{Leap}}$ in the Boolean case and $d^{\mathrm{Leap}/2}$ in the Gaussian case ([[abbe2023leap]], Propositions 1 and 2). The paper states that the $d^{\mathrm{Leap}}$ scaling for Boolean functions matches the total time of its conjecture, and that for Gaussian functions it proves only the smaller $d^{\mathrm{Leap}/2}$ bound and conjectures the Boolean scaling ([[abbe2023leap]], Section 2). The lower bounds are for linear and correlational statistical query methods, not for online SGD itself, which the paper notes (Remark 2).

## Relation to other ideas

The paper relates the leap to the [[information exponent]]: it says the leap complexity is related to that quantity, and that the information exponent is a coefficient which applies at a typical initialization, while the leap controls the whole trajectory through several saddles ([[abbe2023leap]], Section 1.3). A single monomial has leap equal to its degree, which the paper's examples state ([[abbe2023leap]], Definition 1).

The dynamic the staircase organizes is [[saddle-to-saddle dynamics]]: a sequence of plateaus, each ending when a new set of coordinates is found ([[abbe2023leap]], Section 1.2). A parity is the other extreme: its single monomial is leap $P$, and the paper says a degree-$P$ monomial is found only after about $d^{P-1}$ steps ([[abbe2023leap]], Section 1); [[Sparse parity]] is the model system of that target.

The separation from fixed features is the one in [[Limitations of the kernel regime]]: the paper's lower bound for linear methods is stated in terms of the degree, not the leap, so the bound has the same exponent for a staircase and for a monomial of the same degree ([[abbe2023leap]], Proposition 1). What the staircase picture leaves open is the general conjecture for vanilla SGD, the case of leaps that decrease, and targets with more than a bounded number of relevant coordinates; the wiki lists the results it does have under [[Feature learning in deep non-linear networks]].
