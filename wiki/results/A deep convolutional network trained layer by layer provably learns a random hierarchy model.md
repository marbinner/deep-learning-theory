---
type: result
kind: theorem
summary: A convolutional network matched to the tree of a random hierarchy model and trained one layer at a time learns the labels from at most q to the power D samples, times factors for the signal strength and the small parameters.
rigor: proved
provenance: published
source: "[[ren2026provable]]"
locator: "Theorem 4.1, with Proposition B.1"
assumes: ["[[Random hierarchy model (definition)]]", "[[Distinguishable first patches in a random hierarchy model]]", "[[Convolutional network matched to the tree of a random hierarchy model]]", "[[Layer-by-layer ridge training on the first patch of a hierarchy]]"]
quantity: ["[[Sample complexity of a task]]"]
supports: ["[[Deep networks learn the random hierarchy model from polynomially many samples]]", "[[Signal against sampling noise sets the sample complexity of the random hierarchy model]]"]
models: ["[[Random hierarchy model]]"]
architectures: ["[[Convolutional networks]]"]
about: ["[[Role of depth in feature learning]]", "[[Feature learning in deep non-linear networks]]", "[[Hierarchical learning and backward feature correction]]"]
review: draft
---

Let the data come from a [[Random hierarchy model (definition)|random hierarchy model]] of depth $D$, branching factor $s$ and vocabulary size $v$, with $q$ synonyms for each symbol and $v$ labels, whose rules satisfy [[Distinguishable first patches in a random hierarchy model]] with constants $\kappa$ and $\gamma$. Train a [[Convolutional network matched to the tree of a random hierarchy model]] by [[Layer-by-layer ridge training on the first patch of a hierarchy]]. Then for every $\delta \in (0, 1)$ the widths, the penalties, the learning rates and the numbers of steps can be chosen so that, with probability at least $1 - \delta$, the output on every input is within $o(1)$ of the one-hot vector of its label, from a number of samples

$$n \le \operatorname{poly}\bigl(\kappa, q, v, s, D, \log(1/\delta)\bigr)\, \frac{q^{D}}{\gamma^{2}} .$$

The width of the layers and the number of gradient steps are bounded by a polynomial in $1/\gamma$, $\kappa$, $v$, $s$, $D$, $\log(1/\delta)$ and $q^{D}$.

If the rules are drawn at random with the first symbol of a representation kept uniform, and $q$, $v$ and $s$ are of the order of $\log d$ and $D$ of the order of $\log d / \log\log d$ for inputs of length $d = s^D$, then the condition on the signal holds with high probability with $\gamma \ge d^{-o(1)}$. The number of samples is then at most $q^{D}\, d^{\,o(1)}$, which is polynomial in the length of the input.

> [!notation]
> - $\delta$ — the probability of failure allowed.
> - $\operatorname{poly}$ — a polynomial in the quantities named, with an absolute constant as its degree.

```quote
Then, we can train a learner model (1)–(2) with the RBF random features (6) using the layerwise gradient descent described in Section 2.3 to learn this RHM instance with probability at least $1-\delta_{\mathop{\mathbb{P\/}}}$ [...] Moreover, the number of samples we need is at most $\poly(\kappa,m,V,s,L,\log(1/\delta_{\mathop{\mathbb{P\/}}}))K_{\rho}^{-2}m^{L}$, and the model width and number of gradient descent steps are both bounded by
```

## Proof

The source proves the theorem in Appendix A, one layer at a time.

The best prediction of the label from the first patch of a level is the vector of label probabilities given that patch. Synonyms have the same vector, and other patches have vectors that differ by at least the size of the signal. Ridge regression on random Fourier features learns this vector up to an error that falls with the number of samples. So after a layer has been trained, its outputs form one tight cluster for each symbol of the next level, and the clusters are apart.

The fixed features of the next layer turn clusters that are apart into nearly orthogonal vectors, and points of one cluster into nearly equal ones, when the width of the Gaussian kernel lies between the two distances. The next regression then starts from almost ideal inputs. If the error at each level is smaller than the signal at that level by a polynomial factor, the errors do not build up over the layers.

A level at which the signal is of the order of $\gamma\, q^{-(D-k+1)/2}$ needs a number of samples of the order of the inverse square of the signal. These numbers grow geometrically towards the input, so the first layer dominates the sum and gives the factor $q^{D}/\gamma^2$.

## Remarks

- **What part of training is covered.** Every layer is trained to the accuracy that the next one needs, so the result covers the whole procedure, up to a network that predicts the label. The procedure is not the usual joint training of all layers.
- **Against the measured law.** [[Deep networks learn the random hierarchy model from polynomially many samples]] finds a number of samples of the order of $C q^D$, with $C$ classes, for networks trained by SGD on the cross-entropy. The theorem has the same factor $q^D$ in a number of samples that suffices, times a polynomial in the small parameters, for another procedure, another loss and a learner that is given the tree. It does not show that this many samples are needed.
- **No bound on shallow networks.** The theorem bounds the samples that suffice for this deep learner. That shallow networks need exponentially more is measured in [[Two-layer networks are cursed on the random hierarchy model]], and the source refers to that measurement for the comparison.
- The source writes the depth `L`, the number of synonyms `m` and the vocabulary size `V`, and counts the levels from the label.
