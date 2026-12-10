---
type: result
summary: With Gaussian weights and a continuous activation that has a linear envelope, the output of a fully connected network converges in distribution to the neural network Gaussian process as the widths of all hidden layers grow together.
rigor: proved
kind: theorem
provenance: published
source: "[[matthews2018gaussian]]"
locator: "Theorem 4"
assumes: ["[[Gaussian initialization of a fully connected network]]", "[[Activation with a linear envelope]]"]
uses: ["[[Neural network Gaussian process (definition)]]"]
review: draft
---

Let a fully connected network satisfy [[Gaussian initialization of a fully connected network]] with depth $L$, and let its activation $\varphi$ be continuous and have [[activation with a linear envelope|a linear envelope]]. Let $h_1, \dots, h_{L-1} : \mathbb{N} \to \mathbb{N}$ be strictly increasing functions, and for each $n$ let hidden layer $l$ have width $m_l = h_l(n)$; the output width $m_L$ stays fixed. Then for every countable set of inputs, as $n \to \infty$ the output converges in distribution, in the product topology on $\mathbb{R}^{\mathbb{N}}$, to the [[Neural network Gaussian process (definition)|neural network Gaussian process]] with mean zero and covariance $K^{(L)}$.

> [!notation]
> - $h_l$ — the width function of hidden layer $l$: it gives the width $m_l$ as a function of the sequence index $n$.

## Proof

In the source, Section 6, with Appendix A for the central limit theorem for exchangeable sequences and Appendix B for the details. The proof reduces convergence in distribution to convergence of every finite linear projection of the outputs (Lemma 6), writes a projection as a sum of exchangeable summands, and applies the central limit theorem of Blum et al. in the form of Lemma 10; the conditions are checked by induction through the layers.

## Remarks

- The theorem is about the distribution of the network's output at initialization. It says nothing about a network trained by gradient descent.
- In the limit the components of the output are independent, since the limiting covariance carries a Kronecker delta between components $i$ and $j$ (Equation (9) and Section 2.3 of the source), and identically distributed, since the weights and biases are i.i.d. across components.
- Convergence is over a countable set of inputs, in the product topology. The source says in Section 2.2 that continuity, boundedness and differentiability of the sample paths are not covered.
- The widths may grow at different rates, as long as each width function is strictly increasing. Corollary 5 of the source is the case in which every hidden layer has the same width $m$ and $m \to \infty$.
- The source counts the hidden layers as `D` and writes the output dimension as `L`; this wiki's $L$ counts the output layer, so the source's `D` is $L - 1$ here.
- The source scales the weight variance of each layer from the second on as `C_w^(mu) = Ĉ_w^(mu) / n_{mu-1}` (Equation (6)), and leaves the first layer's variance `C_w^(1)` free; it imposes no `1/d` scaling on the inputs. This note's `assumes` names [[Gaussian initialization of a fully connected network]], which sets the first layer's variance to $\sigma_w^2/d$, so the `assumes` lists a wiki convention that agrees with the source when `C_w^(1) = σ_w^2/d`, and is stronger than Theorem 4 needs at the first layer.