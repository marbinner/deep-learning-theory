---
type: concept
summary: "Targets built as hierarchies of low-dimensional functions, which deep networks approximate without the curse of dimensionality."
home: "[[Expressivity]]"
prerequisites: []
frameworks: []
models: ["[[Teacher-student setup]]", "[[Two-layer network]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> A target that is a composition of $L$ low-degree layers is a polynomial of degree $2^L$: [[allen2020backward]] prove that a deep quadratic network trained by a variant of SGD learns one such target from polynomially many samples and in polynomial time, while a two-layer network of bounded width and degree cannot represent it, and no kernel method learns it from fewer samples than the number of its monomials.

**Compositional functions** are the targets of deep learning in the literal sense: a function built as a composition of simpler layers, each a linear operator followed by an activation — the source writes the target as a composition of layers `h_1`, `h_2`, …, `h_L`. Two questions about such targets sit on this page. The first is approximation: the hub's summary of this page says that deep networks approximate them without the curse of dimensionality, and a quadratic network of depth $L$ represents a composition of $L$ quadratic layers exactly — the target is a polynomial of degree $2^L$, but the network computes it with $L$ layers of width $d$, not with a grid over the monomials of that degree. The second is learning, and it is where the precise results are: [[allen2020backward]] define a concept class of such targets — the [[hierarchical target network]], whose layers have bounded width and whose coefficients fall off from layer to layer — and prove one positive and two negative results about it. The positive result trains a quadratic DenseNet by a variant of SGD; the negative ones bound what any kernel method and any narrow two-layer network can do on the same class. What the page does not claim is what the hub summary gestures at beyond these results: that compositional structure in general is the reason deep networks avoid the curse of dimensionality. No theorem in the wiki states that; the class [[allen2020backward]] analyse is built to be learnable, its depth grows slower than $\log \log d$, and its activations are quadratic.

## Intuition

The degree is the reason the class is hard and the reason it is deep. Each layer of a quadratic network squares its input, so the features of layer $\ell$ are polynomials of degree $2^{\ell-1}$ in the input and the target of depth $L$ is a polynomial of degree $2^L$; the class therefore contains polynomials whose degree grows with the dimension once the depth grows with it. A method that learns the target in one shot must estimate a function of that degree in $d$ variables: the number of monomials of degree $2^{L-1}$ is $\binom{d}{2^{L-1}}$, a power of the dimension, and a kernel method has to write them all down. A hierarchical method instead learns one quadratic function at a time, and each layer it learns is a degree-2 step towards the target.

The source's worked example makes the two obstacles concrete, with $L = 3$ and $d = 4$ and a target whose deep part is multiplied by a small coefficient $\alpha$. The first obstacle is the basis: the second layer can fit the same low-degree signal in many ways, and most of them are not the basis the third layer needs — the source shows that a quadratic function of one pair of fitting features cannot produce the third layer's remainder, so the layer must learn not only a good fit but the *right* features. Over-parameterization with random initialization is what makes the right basis learnable: a wide layer represents the same signal in a richer family of features, one that a quadratic readout of the layer above can use. The second obstacle is over-fitting to the high-complexity part of the target: the best quadratic of the current features can differ from the target's by an amount of order $\alpha$, because the part that forces the difference lies beyond the layer's degree, and no amount of width removes it. What removes it is training the layers together: the layer above absorbs the $\alpha$-error remainder up to an $\alpha^2$ error, and the corrected features of the lower layer then feed it back — the mechanism the source calls *backward feature correction*, and the reason layerwise training, which has no backward pass into the lower layers, performs much worse than training all layers together.

> [!note] Why the coefficients must fall off
> The readout coefficients $\alpha_\ell$ of the target decrease from layer to layer — the *information gap* — and the source argues the gap is what makes the class natural rather than a technical convenience. In its classification reading, $\alpha_\ell$ is the increment in classification accuracy that the $\ell$-th layer brings over the $(\ell-1)$-th, so a target with an information gap has fewer and fewer examples that need the deeper layers; on CIFAR-10 the source reports that a two-layer network classifies over 75% of the images while going from depth 7 to depth 8 gains under 1%. The gap also keeps the correction local: when the lower layers already fit most of the label, the features they learn are close to the target's, and backward correction moves them only a little. The source cites empirical evidence that removing the gap makes hierarchical learning fail even on teacher-student data.

## The smallest model that shows it

The smallest model in which the page's question is stated exactly is the [[Teacher-student setup|teacher-student model]] of [[allen2020backward]]: the labels are the values of one target from the class, the inputs are isotropic Gaussian, and the learner is a network of the same depth as the target. Within it, the positive and the negative results are stated on two different instances of the class, and both instances are small in the width of their layers:

- the positive result (Theorem 1 of the source) is stated for every target of the class in the parameter regime of its Section 3 — bounded, non-increasing widths, well-conditioned weights, and the information gap;
- the kernel lower bound (Theorem H.1) is stated on the width-one instance, in which every layer of the target has width $m_\ell = 1$ and the two weight vectors of each layer are drawn uniformly from the vectors with $2^{L-1}$ nonzero entries, each equal to $1/\sqrt{2^{L-1}}$;
- the two-layer representational bound (Theorem H.6) is stated on a target of width $d$ in its second layer and width $1$ above it, whose third and higher layers are averages of all the coordinates.

The source notes that its positive result learns both hard instances, so the lower bounds are not about targets the deep learner fails at; the separation is between a hierarchical learner and the non-hierarchical ones, on the same class. The width-one instance is also the smallest place where the degree can be seen: with every layer of width one the target is a single composition chain, and the lower bound counts its monomials directly.

## Formal statement

The target class is the object every statement below is about. A [[hierarchical target network]] of depth $L$ is a composition of quadratic layers with skip links, read out as the sum of the layers weighted by coefficients that decrease from layer to layer; its features are polynomials of degree $2^\ell$ in the input.

![[Hierarchical target network]]

The positive result is the learning theorem. Its conditions are the conditions of the class above together with the parameter regime of the source's Section 3: the depth grows slower than $\log \log d$, the widths do not increase, the weights are well conditioned, and the coefficients have the information gap.

![[A deep quadratic network learns a hierarchical target in polynomial time]]

The first negative result bounds what any kernel method can do on the class. For every Mercer kernel and every sample size below a constant times the number of monomials of degree $2^{L-1}$, at least 99% of the width-one targets have population risk bounded below by a power of the last layer's coefficient.

![[No kernel method learns the hierarchical target from fewer samples than its monomials]]

The second negative result bounds what a two-layer network can represent, whatever its training rule: every two-layer network with at most a super-polynomial number of neurons and polynomial activations of degree at most $2^{L-1}$ has squared error bounded below on the class.

![[A two-layer network with at most a super-polynomial number of neurons cannot represent the hierarchical target]]

The two lower bounds are the same statement in two languages: a kernel method must estimate the monomials of degree $2^{L-1}$ individually, and a two-layer network of bounded size cannot compute them at all. The deep learner needs neither: it computes the monomials as a composition of quadratics.

## Evidence and limits

The positive result is a theorem with a training rule built around the analysis. The source trains a re-parameterization of the quadratic DenseNet — each weight matrix written as a product of a fixed random matrix and trainable matrices — with added distillation regularizers and a layerwise pre-training schedule, starting from a zero initialization; it is not vanilla SGD on the network as written, though the source reports the schedule performs like training all layers together in its experiments. The activation is the square, not the ReLU: the source calls the quadratic activation a theoretical convenience and reports that quadratic and ReLU networks perform similarly on its CIFAR experiments, but the theorem is stated only for the quadratic one. The target is a teacher-student target from the same class as the learner, and the source's own experiments on CIFAR show the mechanism (backward feature correction) at work, but the theorem says nothing about image data.

The depth is restricted. $L = o(\log \log d)$ is needed because the target's degree is $2^L$ and the source must keep the network's output polynomial in $d$; the kernel lower bound is stated for $L \le (\log \log d)/100$. The information gap is a condition of the class, and the source's own cited experiment reports hierarchical learning failing when it is removed. The widths of the target are bounded by a power of the dimension that shrinks with the depth, and the condition numbers of its weights grow at most doubly exponentially in the depth — conditions the source argues hold for practical networks, and they are the constants of one theorem.

The negative results are about representation and about one estimator family, not about training. The kernel bound covers Mercer kernels and their regressions on the sample, so it covers kernel ridge regression and any fixed feature map, but it says nothing about algorithms that are neither; the source says it knows of no other simple algorithm that learns the class in polynomial time. The two-layer bound holds for every training rule, because it bounds what the architecture represents with that many neurons; it says nothing about deeper networks or wider ones. Neither bound excludes an efficient algorithm outside the settings it covers.

What the page does not have is a theorem that compositional structure in general buys: the class is built so that the deep learner wins, and the wiki has no result comparing a deep and a shallow learner on the same target beyond the two bounds above. The open problem [[Role of depth in feature learning]] asks exactly that, and the source's own statement of its contribution is the mechanism — backward feature correction — rather than a general avoidance of the curse of dimensionality.

## Relation to other ideas

- [[Curse of dimensionality]] is the phenomenon this class is built to avoid. The hub's summary says deep networks approximate compositional targets without it; what the wiki proves is narrower: a deep quadratic network learns one constructed class in polynomial time, and the non-hierarchical learners provably fail on it.
- [[Approximation rates]] is the sibling page on the expressivity side. Its Sobolev and Barron targets are assumed nothing about composition; the hierarchical target is degree $2^L$, far beyond the smoothness those rates assume, and the source's discussion says real data have the structure the Sobolev assumption ignores.
- [[Depth separation]] is the related question on the representation side: how much shallower networks lose on functions a deep one computes compactly. The two-layer bound above is one instance of that loss, for one constructed class.
- [[Hierarchical learning and backward feature correction]] is the learning side of this page, planned on the Feature learning hub: the mechanism the source identifies, and the results that show what it buys in training.
- [[Limitations of the kernel regime]] is the body of results this page's kernel bound joins: targets that a network learns from few samples and every kernel method needs far more for.
- [[Kolmogorov-Arnold representation]] is the classical statement that every continuous multivariate function *is* a composition of simpler ones; this page is about what a network can learn efficiently when the target is such a composition, and the Kolmogorov-Arnold form says nothing about which composition a target has.
- [[Role of depth in feature learning]] is the open problem the results sit under: what depth adds to learning, as opposed to representation, in a setting that can be analysed.