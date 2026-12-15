---
type: concept
summary: "Every continuous function on the unit cube is exactly a sum of 2d+1 univariate functions of sums of univariate functions of the coordinates, the inner ones independent of the function, and what this does and does not give a network."
home: "[[Expressivity]]"
prerequisites: []
frameworks: []
models: []
explains: []
status: established
review: draft
---

> [!claim]
> Every continuous function of $d$ variables on the unit cube is exactly a sum of $2d+1$ one-variable functions, each applied to a sum of one-variable functions of the coordinates. The inner one-variable functions can be chosen once and for all; only the $2d+1$ outer ones depend on the function.

The **Kolmogorov-Arnold representation** is an exact formula for a multivariate function in terms of univariate functions and addition. It answers a precise form of the question whether a function of several variables needs genuinely multivariate building blocks: it does not, if a sum of one-variable functions, each applied to a sum of one-variable functions of the coordinates, is allowed. The formula is a network with univariate functions on its edges rather than scalar weights, and it is where [[mukerjee2026approximation]] begins its chapter on Kolmogorov-Arnold networks. Two features decide what it means for networks: the one-variable functions that it produces are not smooth in general, and the outer functions depend on the target. It is a representation theorem and not an approximation theorem, so it bounds neither the number of parameters an approximation needs nor what training finds.

## Intuition

Read the formula from the inside out. Each coordinate $x_j$ passes through $2d+1$ one-variable functions $\psi_{q,j}$, one for each term. Term $q$ adds the $d$ numbers $\psi_{q,1}(x_1), \dots, \psi_{q,d}(x_d)$ and applies one more one-variable function $\Psi_q$ to the sum. The output is the sum of the $2d+1$ terms. The only operation that ever sees more than one number at a time is addition.

Compare this with a [[Two-layer network (definition)|two-layer network]]. There a hidden unit computes $\varphi(w^\top x + b)$: one fixed activation, one direction $w$ and one offset per unit, and the directions are free. In the Kolmogorov-Arnold representation the directions are not free at all — every inner function acts on one coordinate — and the freedom sits in the univariate functions: one inner function for each term and each coordinate, and one outer function for each term. The classical form has $2d+1$ outer functions, each a continuous function of one variable that depends on the target; the inner functions are chosen independently of the target, and in the form of [[The Kolmogorov-Arnold representation extends to every function on the unit cube|the extension]] they can all be built from one fixed continuous function, evaluated at shifted coordinates and multiplied by explicit weights ([[ismailov2026addressing]], Remark 1). The classical theorem spends $d(2d+1)$ inner functions and $2d+1$ outer ones; the extension still has $d(2d+1)$ inner functions, with a single outer function. That is how a fixed, small number of terms represents every continuous target exactly, and it is also why the theorem does not supply a finite parameter count.

Which functions depend on the target is the point that is easiest to lose. The inner functions $\psi_{q,j}$ can be chosen independently of $f$: once the dimension is fixed, they are the same for every continuous function. Only the $2d+1$ outer functions $\Psi_q$ depend on $f$. A stronger form, which [[ismailov2026addressing]] attributes to Lorentz and Sprecher, fixes the inner functions to be nondecreasing and uses a single outer function.

## The smallest model that shows it

For $d = 1$ the formula has three terms, each a one-variable function of $x_1$. The smallest case with content is $d = 2$, where the formula reads

$$f(x_1, x_2) = \sum_{q=1}^{5} \Psi_q\bigl(\psi_{q,1}(x_1) + \psi_{q,2}(x_2)\bigr).$$

There are ten inner functions and five outer ones, and each of the five terms depends on the pair $(x_1, x_2)$ only through the single number $\psi_{q,1}(x_1) + \psi_{q,2}(x_2)$. The number of inner functions is the number of pairs of a term and a coordinate, $d(2d+1)$: ten for two coordinates, twenty-one for three, and fifty-five for five. It grows with the square of the dimension, while the number of terms grows only linearly.

What the small case shows is where the exactness comes from. The Kolmogorov-Arnold form does not compete on directions: each inner function acts on one coordinate, fixed in advance, and everything that the target does with more than one coordinate at a time is carried by the sums and by the outer functions. A network with ten inner functions and five outer ones is exact, and the price is that the five outer functions are continuous functions of one variable, which the theorem does not specify by finitely many numbers, while the ten inner ones can be fixed once and for all. The theorem says nothing about whether those five functions can be stored or learned.

## Formal statement

The classical theorem covers continuous functions on the unit cube, with the inner functions independent of the target and the outer ones depending on it.

![[Kolmogorov-Arnold representation theorem]]

The form that fixes the inner functions and leaves one outer function is the one that a bound on the width of a two-hidden-layer network uses.

![[Kolmogorov-Arnold representation with fixed inner functions]]

Neither statement covers discontinuous targets. The representation does extend to them, with a single outer function that inherits the continuity and boundedness of the target.

![[The Kolmogorov-Arnold representation extends to every function on the unit cube]]

## Evidence and limits

- **The domain.** The theorem is stated on the unit cube, and it holds on any compact set: a continuous function on a compact set extends continuously to a closed cube containing it, and the theorem applies to the extension ([[ismailov2026addressing]], Remark 1). The statement for an arbitrary bounded domain does not follow, as it is often presented, from the original theorem for continuous functions: a function on a bounded domain need not extend continuously to a cube, and the function $x_1 x_2 / x_3$ on $(0, 1)^3$ is the example [[ismailov2026addressing]] gives in Remark 1. The statement itself is valid, and the paper derives it from [[The Kolmogorov-Arnold representation extends to every function on the unit cube|the extension to every function]] as its Corollary 1 (Remark 1, Corollary 1).
- **Continuity of the target.** The classical theorem is for continuous functions. [[ismailov2026addressing]] notes in Remark 1 that the reading "addition is the only true multivariate operation" is not a consequence of the original theorem: an operation that involves a division, such as $x_1 x_2 / x_3$, is continuous on $(0,1)^3$ but cannot be extended continuously to the cube, and the original theorem says nothing about it. What carries the reading is the extension to every function, not the theorem of Kolmogorov and Arnold.
- **Smoothness of the inner functions.** The representation is exact, but its univariate functions need not be smooth. [[mukerjee2026approximation]] writes that the representation is highly non-unique and that the inner functions are not smooth in general (Section 3.1), and [[ismailov2026addressing]] writes in Remark 4 that they can be at most from the Lipschitz class. The approximation results for the networks built on the theorem instead take as their hypothesis that the target is exactly a KAN whose every edge function is $(k+1)$-times continuously differentiable ([[mukerjee2026approximation]], Section 3.3).
- **What depends on the target.** The inner functions are universal, so the representation is not a statement that one fixed network, with one fixed activation, represents every target. In the classical form the outer functions depend on $f$; in the form with fixed inner functions one outer function does. Either way the layer that depends on the target is one layer of univariate functions.
- **What the theorem does not say.** It is not an approximation theorem: it gives the target exactly, with a number of terms fixed by the dimension, and it says nothing about the accuracy of a network of a given size. It says nothing about the number of parameters needed to store the univariate functions, nothing about training, and nothing about generalization. [[mukerjee2026approximation]] reviews the networks built on it in Section 3, where the approximation theorem for spline-based networks takes as its hypothesis that the target is exactly a KAN of depth $L$ whose every edge function is $(k+1)$-times continuously differentiable (Theorem 3.2), and notes in Section 3.2 that a deeper network may have a smooth representation where the depth-two form has none.

## Relation to other ideas

- **Universal approximation.** The [[Universal approximation theorem]] says that one fixed activation, with free directions and a width that grows with the accuracy, approximates every continuous function. The Kolmogorov-Arnold representation keeps the depth and the number of terms fixed, at $2d+1$, and gives the target exactly, at the cost of replacing the one fixed activation and the free directions of a two-layer network by univariate functions of the coordinates. The representation theorem gives the target exactly, with a number of terms fixed by the dimension; the approximation theorems bound the error of a family whose size grows with the accuracy.
- **Why the exactness is not a rate.** An exact representation by continuous univariate functions does not say how many parameters approximate a target to an accuracy; the [[Approximation rates]] of a network are bounds of that other kind, and [[Curse of dimensionality]] is the statement that for a merely continuous target they can grow exponentially with the dimension. The survey's approximation theorem for spline-based Kolmogorov-Arnold networks makes the gap explicit: its rate is independent of the dimension, but it takes as its hypothesis that the target is exactly a KAN whose every edge function is $(k+1)$-times continuously differentiable ([[mukerjee2026approximation]], Section 3.3).
- **Depth.** The representation is a network of depth two and shape $[d, 2d+1, 1]$. [[mukerjee2026approximation]] gives in Section 3.2 the example $f(x_1,x_2,x_3,x_4)=\exp(\sin(x_1^2+x_2^2)+\sin(x_3^2+x_4^2))$, which a depth-3 KAN with shape $[4,2,1,1]$ represents with smooth components, while there may not exist a depth-2 KAN representing it with smooth activations.
- **Kolmogorov-Arnold networks.** A Kolmogorov-Arnold network puts a learnable univariate function on every edge and sums at the nodes, so the representation is its depth-two special case with shape $[d, 2d+1, 1]$ ([[mukerjee2026approximation]], Definitions 3.1 to 3.3 and Remark 3.1). The representation theorem then says that this shape can represent any continuous function; the approximation results for these networks bound the error of spline-based KANs for a target that already has a smooth KAN representation (Theorem 3.2).
- **Hilbert's thirteenth problem.** [[mukerjee2026approximation]] traces the theorem to the works of Kolmogorov and Arnol'd and says that it resolves a variant of Hilbert's thirteenth problem: Hilbert had conjectured that the solutions of general seventh-degree algebraic equations require genuinely multivariate functions in the coefficients, which implies that there exist continuous functions of three variables that cannot be expressed as a composition and sum of functions of two variables (Section 3.1).
