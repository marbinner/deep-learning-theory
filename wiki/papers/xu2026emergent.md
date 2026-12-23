---
type: paper
title: "Emergent Low-Rank Training Dynamics in MLPs with Smooth Activations"
authors: [Alec S. Xu, Can Yaras, Matthew Asato, Qing Qu, Laura Balzano]
year: 2026
venue: "NeurIPS 2026"
arxiv: "2602.06208"
summary: "For a two-layer network with a smooth activation and a fixed second layer, bounds how much each step of gradient descent changes the first-layer weights outside one block that is fixed at the start."
review: draft
---

## What it shows

The theory is about a network $W^{(2)} \varphi(W^{(1)} x)$ with $k$ outputs, where $k < d/2$, and width $m \ge d$. Only $W^{(1)}$ is trained, by gradient descent on the squared error of all examples. The inputs are whitened, which means $X^\top X = I_d$. The activation is zero at zero and has bounded first and second derivatives. At the start $W^{(1)}$ has orthogonal columns of length $\varepsilon$. The errors on the training examples are assumed to stay bounded (Assumptions 3.2 to 3.4).

**Theorem 3.5.** Let $\varepsilon$ and the learning rate be small enough. There are orthogonal matrices $U$ and $V$ that depend only on the first-layer weights and their gradient at the start. They split $U^\top W^{(1)}_t V$ into four blocks. The main block has $m-d+2k$ rows and $2k$ columns. For each of the other three blocks, written $Z_t$, the change in one step satisfies

$$\lVert Z_{t+1} - Z_t \rVert_{\mathrm{F}} \le \eta \sqrt{s_1(G_t)^2 A_t^2 + (d-2k)\, s_{k+1}(G_t)^2} .$$

The bound is small if the gradient $G_t$ is close to a matrix of rank $k$ and if its $k$ leading singular directions have not turned far from those at the start. Theorem D.10 is the formal version, with explicit conditions on $\varepsilon$ and $\eta$.

- **Corollary 3.7** makes the bound explicit under a further assumption. The gradient and its $k$ leading singular values have to shrink geometrically, and the next singular value has to stay below a threshold (Assumption 3.6). The square root is then at most a constant times $\varepsilon$ in the first step. Later it is at most a constant times a factor that decays geometrically.
- The proof uses that the activation is smooth. For the ReLU and a Gaussian start, Proposition C.1 bounds a trailing singular value of the first gradient from below. The authors conclude that this value does not shrink with $\varepsilon$ if the width is large enough, and measure the same (Appendix C).
- In experiments in the setting of the theorem, the main block has almost all of the change of the weights over the whole run of 100 epochs (Figure 3, with $d=64$, $k=4$ and $m=72$).
- In experiments with four layers the same is seen in each of the first three. It also holds with cross-entropy, inputs that are not whitened, and SGD with momentum. It holds less well with Adam and Muon (Section 4, Figures 4 and 5).
- Networks with smaller matrices do nearly as well as full ones on Fashion MNIST if they start in the subspaces that the theory names. From random subspaces they do much worse (Section 5.1.1).

The three small blocks are the analogue of the part that does not learn in the deep linear networks of [[yaras2024compressible]] (Section 3.2).

## Limits

- Theorem 3.5 bounds the change in one step. The paper states no bound on the sum of these changes over a run. That the sum stays small is seen in experiments.
- The main block is of size $2k \times 2k$ only if $m = d$, which is the case that the paper discusses after the theorem. For a wider network it has $m-d+2k$ rows, a number that grows with the width.
- Assumption 3.6, on which Corollary 3.7 rests, is supported by measurements and not proved. The authors call it "quite strict in broader cases" (Section 3.2).
- The authors list as limits the fixed second layer, the use of all examples in every step, the whitened inputs, the orthogonal start and the small number of outputs. They say that it is unclear whether the results extend to other architectures (Section 7.1).

> [!notation]
> - $\varepsilon$ — the scale of the first layer at the start, so that $W^{(1)\top}_0 W^{(1)}_0 = \varepsilon^2 I_d$.
> - $U$, $V$ — orthogonal matrices of sizes $m \times m$ and $d \times d$, fixed during training.
> - $Z_t$ — one of the three blocks of $U^\top W^{(1)}_t V$ other than the main block, at step $t$.
> - $G_t$ — the gradient of the loss with respect to $W^{(1)}$ at step $t$.
> - $s_j(G)$ — the $j$-th largest singular value of the matrix $G$.
> - $\mathrm{F}$ — the label of the Frobenius norm, in $\lVert \cdot \rVert_{\mathrm{F}}$.
> - $A_t$ — how far the spans of the $k$ leading singular vectors of $G_t$, left or right, have turned away from those of $G_0$. It is the larger of the two values of the root of the sum of the squared sines of the angles between the spans.
