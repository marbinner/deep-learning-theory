---
type: paper
title: "A Generalization Bound for Nearly-Linear Networks"
authors: [Eugene Golikov]
year: 2024
venue: "Transactions on Machine Learning Research (TMLR), 2024"
arxiv: "2407.06765"
summary: Proves a generalization bound for networks whose activation is nearly linear, computable before training, by comparing the network trained by gradient flow with a proxy built from the weights of a trained linear network.
review: draft
---

## What it shows

The network is fully connected and without biases, has one output and any depth $L \ge 2$, and uses a leaky ReLU of negative slope $1-\varepsilon$ with $\varepsilon \in [0,1]$. It is trained by gradient flow on the squared loss with labels $\pm 1$ and whitened inputs (Section 5.1).

- **Theorem 5.2** bounds the test error by the margin error on the training sample, a term that counts the parameters of the proxy, and a deviation of order $\varepsilon$ or $\varepsilon^2$. The last two terms are known before training. They do not depend on the width and grow as $\sqrt{d}$ with the input dimension.
- **The weights are bounded by one scalar equation** (Lemma 7.1; the proof is in Section 7.3.1 for two layers and in Appendix D.1 for more). If $\lVert W^{(l)} \rVert \le \beta$ for every layer at the start, then $\lVert W^{(l)} \rVert \le u(t)$ for every layer at time $t$, where

$$\frac{\mathrm{d}u}{\mathrm{d}t} = c \, u^{L-1} , \qquad u(0) = u_0 .$$

- Eq. (9) of the theorem is the solution: $u(t) = u_0 \exp(ct)$ for $L = 2$, and $u(t) = \bigl( u_0^{2-L} - (L-2)\,c\,t \bigr)^{1/(2-L)}$ for $L \ge 3$, which is infinite at the finite time $u_0^{2-L}/((L-2)\,c)$. The constants $c$ and $u_0 \ge \beta$ are explicit in $\beta$, $\varepsilon$, $L$, the stable rank of the first layer at the start and the correlation of the whitened inputs with the labels.
- On MNIST as a two-class task with images reduced to 7x7 pixels, the bound for a partially trained network of two layers is not vacuous at $\varepsilon = 0.001$, and at $\varepsilon = 0.01$ if the first layer starts with rank one (Section 6).

## Limits

- The bound on the weights uses Assumption 5.1: the correlation of the residual with the inputs is never larger in norm than at the start. The paper proves this for linear networks (Appendix E) and checks it in experiments for the others (Figure 7).
- The proof bounds the residual by its value at the start and ignores that the loss falls. The author expects $u(t)$ to be quite loose for this reason (Appendix A.2), and the bound on the test error diverges with the training time (Section 5.3).
- The theorem and the appendix differ in the constant $u_0$: with the paper's `\rho` for the square root of the stable rank of the first layer, the definitions in Theorem 5.2 give a factor `\sqrt{\rho}` where Eqs. (73) and (77) have `\rho`. The two agree if the first layer starts with rank one.
- The theorem holds for every $\varepsilon\in[0,1]$, but the bound is not vacuous only if the activation is close to linear: for two layers on MNIST reduced to 7×7 pixels the negative slope has to be at least 0.99, where the ReLU has 0 (Section 2). The bound gets considerably worse with depth (Section 6).

> [!notation]
> - $\varepsilon$ — the distance of the activation from the identity: the negative slope of the leaky ReLU is $1-\varepsilon$.
> - $\beta$ — a bound on the operator norm of every weight matrix at the start.
> - $u$ — the solution of the scalar equation that bounds the weight norms, with $u_0$ its value at the start (`\bar\beta` in the paper).
> - $c$ — the rate constant of the scalar equation (`\bar{s}` in the paper).
