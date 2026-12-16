---
type: concept
summary: "Bounds on how much a network's output changes with its input, the hardness of computing the exact constant, and what a network with a constrained constant can still represent."
home: "[[Expressivity]]"
prerequisites: ["[[Lipschitz constant]]", "[[Multilayer perceptron]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A network's Lipschitz constant bounds how much its output changes with its input and is controlled by a product of layer norms, but computing it exactly is NP-hard even for two-layer ReLU networks, and constraining it can rule out simple functions unless the architecture or the norm is chosen to allow them.

The **Lipschitz constant of a neural network** is the smallest number $\mathrm{Lip}(f)$ such that changing an input by a distance $r$ changes the network's output by at most $\mathrm{Lip}(f)r$ everywhere ([[Lipschitz constant]]). It matters because it turns a worst-case sensitivity question into a single number: a small constant bounds how much an input perturbation can move the output, which is the starting point for adversarial robustness certificates ([[huster2018limitations]]) and for generalization bounds that depend on the product of layer norms ([[bartlett2017spectrally]]). This page treats three questions: how the constant is bounded above from the layers of a network ([[scaman2018lipschitz]]; [[miyato2018spectral]]), how hard it is to compute exactly ([[scaman2018lipschitz]]), and what a network whose constant is constrained can still represent ([[anil2019sorting]]; [[murari2026universal]]; [[shi2026optimal]]).

> [!notation]
> - $r$ — the radius of a perturbation of the input.
> - $c$ — the separation between opposite-class inputs in the robustness proposition of [[huster2018limitations]].
> - $\mathrm{Lip}(f)$ — the Lipschitz constant of $f$, as in [[Lipschitz constant]].
> - $\kappa$ — the budget on the product of induced infinity norms of the weight matrices in the atomic Lipschitz bound of [[huster2018limitations]].
> - $\beta_{ij}$ — the computed Lipschitz constant of the difference between the scores of classes $i$ and $j$ in the robustness certificate of [[huster2018limitations]]; the source writes it $k_{ij}$, which conflicts with the wiki's reserved $k$.
> - $\alpha$ — the smoothness order of the Hölder class in the approximation bound of [[jiao2023approximation]].
> - $\Lambda$ — the norm budget in the induced infinity-norm product bound of [[jiao2023approximation]]; the source writes it $K$, which conflicts with the wiki's reserved kernel symbol.
> - $s$ — the integer part of the smoothness order $\alpha$ in the depth condition of [[jiao2023approximation]]; the source writes it $r$.

## Intuition

For an affine map $x \mapsto W x + b$, the largest change in output per unit change in input is the spectral norm $\lVert W \rVert$; the bias shifts the output and does not change the difference of two outputs. If every activation is 1-Lipschitz, it cannot stretch a difference either. Because the composition of two maps multiplies their Lipschitz constants, the whole network is at most as sensitive as the product of the spectral norms of its weight matrices, a bound that holds for every input and every choice of weights ([[scaman2018lipschitz]], Proposition 1; [[miyato2018spectral]], Section 2.1).

The bound can be loose because it ignores which units are active on a given input. For the absolute value represented by a small ReLU network, the Lipschitz constant is one while the product of the induced infinity norms of the two weight matrices is two ([[huster2018limitations]], Eq. (8)); a direct computation from the same matrices gives spectral norm product two. The [[Split spectral norm product]] replaces each layer's norm by the largest spectral norm of the submatrix on rows and columns that can be active at once, and is tight in examples where the plain product is not ([[shi2026optimal]], Section 2.2).

A bound on the constant is useful for robustness because a perturbation of radius $r$ can move the output by at most $\mathrm{Lip}(f)r$. For a dataset whose opposite-class inputs are separated by more than $c$ in the norm of the proposition, there exists a $2/c$-Lipschitz function that classifies every training point correctly against perturbations of radius less than $c/2$ ([[huster2018limitations]], Proposition 1), although the source notes that such a function is not necessarily easy to learn or to generalize. Controlling the constant layer by layer is the practical route: spectral normalization divides each weight matrix by its largest singular value so that every layer is 1-Lipschitz ([[miyato2018spectral]], Section 2.1).

## The smallest model that shows it

The absolute value on the real line is the smallest example that shows both the looseness of the product bound and the price of a hard constraint. It is computed by the two-layer bias-free ReLU network
$$f(x) = \varphi(x) + \varphi(-x) = \lvert x \rvert,$$
whose weight matrices are $\begin{bmatrix}1 & 1\end{bmatrix}$ and $\begin{bmatrix}1\\-1\end{bmatrix}$. The function is 1-Lipschitz, but the product of the induced infinity norms of the two matrices is $2$ ([[huster2018limitations]], Eq. (8)); the product of their spectral norms is also $2$, as a direct computation from the same matrices. The atomic bound of this representation therefore cannot be below $2$, even though the function itself has constant one.

The same function separates two kinds of constraint. Under the atomic $L_\infty$ product bound, the absolute value is in the class with budget $2$ but not with budget $1$: its slope changes from $-1$ to $1$, and the intrinsic variability of that slope is $4$, while every network with atomic $L_\infty$ budget $\kappa$ has intrinsic variability of its slope along every line at most $2\kappa$ ([[huster2018limitations]], Section 4.2 and Theorem 4.1). Under a layerwise spectral norm bound with monotone elementwise activations, the absolute value cannot be represented at all: it is 1-Lipschitz with gradient norm one almost everywhere and is not linear, so Theorem 1 of [[anil2019sorting]] rules it out.

## Formal statement

### Upper bounds from the layers

The basic bound is the product of the spectral norms of the weight matrices. It is stated for a multilayer perceptron with 1-Lipschitz activations ([[scaman2018lipschitz]], Proposition 1).

![[The Lipschitz constant of a multilayer perceptron is at most the product of its layer spectral norms]]

For ReLU networks the [[Split spectral norm product]] gives a tighter bound than the plain product, and a bound on a product of induced infinity norms also controls the sensitivity in the infinity-norm metric ([[shi2026optimal]], Section 2.2; [[jiao2023approximation]], Section 2). The constant enters generalization bounds through the same product of spectral norms ([[bartlett2017spectrally]], Theorem 1.1).

### Computing the constant

Even for the simplest non-linear architecture, computing the exact constant is hard. The decision problem for a two-layer bias-free ReLU network is NP-hard ([[scaman2018lipschitz]], Theorem 2).

![[Deciding whether a two-layer bias-free ReLU network has Lipschitz constant at most a given bound is NP-hard]]

The source motivates upper bounds and approximation algorithms rather than exact computation, and gives AutoLip for automatically differentiable functions (functions computable in finitely many locally Lipschitz operations whose partial derivatives can be efficiently maximized) and SeqLip for sequential networks ([[scaman2018lipschitz]], Sections 4 and 6). The hardness result is about exact computation; it does not say that a good upper bound cannot be computed.

### What a constrained constant still allows

A constraint on the norm of each layer can exclude functions that are themselves 1-Lipschitz. The first limitation is for networks whose weights have spectral norm at most one and whose activations are monotone, elementwise and 1-Lipschitz ([[anil2019sorting]], Theorem 1).

![[A norm-constrained network with monotone one-Lipschitz activations that preserves gradient norm is linear]]

The atomic $L_\infty$ product bound gives a different limitation, on the variation of the slope along every line ([[huster2018limitations]], Theorem 4.1).

![[An atomically Lipschitz ReLU network bounds the intrinsic variability of its slope along every line]]

Changing the activation removes the first limitation. For the mixed and infinity norm constraints of the source, GroupSort networks are universal approximators of real-valued 1-Lipschitz functions on compact sets ([[anil2019sorting]], Theorem 3).

![[Norm-constrained GroupSort networks approximate every real-valued one-Lipschitz function]]

Under a bound on a product of layer norms, approximation is still possible for smooth targets, but the bound enters the error or the width. With an induced infinity-norm product bound, for a Hölder ball of order $\alpha$ the source proves that the worst-case error is at most of order $\Lambda^{-\alpha/(d+1)}$ for any budget $\Lambda\ge 1$ once the width is at least a positive constant times $\Lambda^{(2d+\alpha)/(2d+2)}$ and the depth is at least $2\lceil\log_2(d+s)\rceil+2$, where $s$ is the integer part of $\alpha$ ([[jiao2023approximation]], Theorem 3.2); the theorem gives this as a sufficient condition on the width, not a proven necessary increase of width with the budget.

![[A norm-constrained ReLU network approximates a Holder target with error of order K to the minus alpha over d plus one]]

With the [[Split spectral norm product]] held fixed, the width and the product do not grow with the accuracy parameter; only the depth does ([[shi2026optimal]], Theorem 4.1).

![[A fixed-width ReLU network of bounded split spectral norm product approximates a Holder target nearly at rate depth to minus smoothness over dimension]]

For the vector-valued 1-Lipschitz class, feed-forward ReLU networks whose affine layers all have spectral norm at most one are dense, with the absolute value approximated rather than represented ([[murari2026universal]], Corollary 4.2).

![[Spectrally constrained ReLU networks approximate every vector-valued Lipschitz function]]

Four architectures with exact absolute-value representation — nonexpansive residual, GroupSort, deep spline and absolute-value networks — are also dense in the vector-valued 1-Lipschitz class ([[murari2026universal]], Corollary 4.1).

![[Nonexpansive residual, GroupSort, spline and absolute-value networks approximate every vector-valued Lipschitz function]]

## Evidence and limits

The upper bounds are proved for arbitrary weights and inputs and are therefore worst-case statements; they do not say how close the product is to the true constant. The source of the product bound notes that existing methods may significantly overestimate the Lipschitz constant ([[scaman2018lipschitz]], Abstract), and the absolute-value example shows a factor of two even for a one-dimensional function ([[huster2018limitations]], Eq. (8)). The split spectral norm product tightens the bound by tracking which units can be active together, but it depends on the representation of the function ([[shi2026optimal]], Section 2.2).

The hardness result is for exact computation of a two-layer ReLU network; the proof reduces the problem to quadratic concave minimization on a hypercube, and the source explicitly leaves open whether its AutoLip and SeqLip upper bounds are close to the true Lipschitz constant or substantially overestimate it ([[scaman2018lipschitz]], Section 3, Appendix A and Section 8). The experiments of Huster et al. show that penalizing an atomic Lipschitz bound improves certified robustness at a cost in accuracy on unperturbed data, and that paired-layer bounds are more expressive but still degrade for oscillating functions ([[huster2018limitations]], Sections 4.1 and 5). Their Proposition 1 shows that a small Lipschitz constant can certify robustness in principle, while their discussion says that the existence of the certifying function does not say it is learnable ([[huster2018limitations]], Section 2).

The expressivity results are conditional on the architecture and the norm. Theorem 1 of Anil et al. requires the gradient norm to be one almost everywhere; it does not rule out every non-linear function of a norm-constrained monotone-activation network ([[anil2019sorting]], Section 3). Their GroupSort theorem is scalar-valued and uses mixed and infinity norm constraints, and they leave open whether 2-norm constrained GroupSort networks are universal ([[anil2019sorting]], after Theorem 3). Murari et al. prove that GroupSort networks whose affine layers have spectral norm at most one, one of the four architectures of their Corollary 4.1, are dense in the vector-valued 1-Lipschitz class ([[murari2026universal]], Corollary 4.1).

The approximation results under a norm constraint leave gaps. For $d>2\alpha$, the upper bound of order $\Lambda^{-\alpha/(d+1)}$ and the lower bound of order $(\Lambda\sqrt{L})^{-2\alpha/(d-2\alpha)}$ for the induced infinity-norm product do not have the same exponent, and the source lists closing the gap as future work ([[jiao2023approximation]], Section 5). The fixed-width construction under the split spectral norm product proves an upper bound on the error and no lower bound on the width or the product ([[shi2026optimal]], Theorem 4.1 and Section 5). The quantitative theorem of Murari et al. covers the four architectures with exact absolute-value representation and excludes spectrally constrained ReLU networks, for which approximating the absolute value adds an error not accounted for in its complexity bounds ([[murari2026universal]], Section 4 and Theorem 5.1). The width of that construction is exponential in the input dimension through a covering number, and the source says it does not aim at optimally sized networks ([[murari2026universal]], Section 5). What width is needed for a compositional target under a fixed norm product is the open problem [[Approximation with stable intermediate layers]].

## Relation to other ideas

The Lipschitz constant is the global worst-case sensitivity of a function and is closely related to the [[law of robustness]], which relates the parameter count of a smoothly fitting network to a lower bound on its Lipschitz constant ([[bubeck2023universal]], Section 3). Through the product of spectral norms it also enters generalization bounds for classification: the leading term of the margin bound of Bartlett et al. scales with the product of spectral norms over the margin ([[bartlett2017spectrally]], Theorem 1.1).

In robustness, a bound on the constant converts a margin into a certified radius: if at an input the difference between the correct and any other class output exceeds $\beta_{ij}r$, where $\beta_{ij}$ is the Lipschitz constant of that score difference, no perturbation of radius $r$ can change the prediction ([[huster2018limitations]], Section 4.1). [[Spectral normalization]] and other norm constraints make this bound computable layer by layer ([[miyato2018spectral]], Section 2.1), while [[Adversarial examples]] are the phenomenon the constant is meant to control ([[szegedy2014intriguing]]).

In approximation theory, the constrained results sit beside the unconstrained rates and the open question of stable intermediate layers ([[Approximation with stable intermediate layers]]; [[shi2026optimal]]; [[jiao2023approximation]]). The [[Split spectral norm product]] is a finer bound than the product of spectral norms and is the quantity held fixed in the fixed-width approximation theorem and in the penalized regression estimator of Shi et al. ([[shi2026optimal]], Section 2.2 and Theorem 4.1).
