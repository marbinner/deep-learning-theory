---
type: paper
title: "Compressible Dynamics in Deep Overparameterized Low-Rank Learning & Adaptation"
authors: [Can Yaras, Peng Wang, Laura Balzano, Qing Qu]
year: 2024
venue: "Proceedings of the 41st International Conference on Machine Learning (ICML 2024), PMLR 235:56946-56965"
arxiv: "2406.04112"
summary: "Proves that gradient descent on a product of square matrices with a low-rank target and an orthogonal start changes only a small fixed block and one further number of each matrix, and uses this to train smaller models."
review: draft
---

## What it shows

The theory is about a deep linear network. A product of $L$ matrices of size $d \times d$ is fitted to a target matrix $\Phi$ in squared error, by gradient descent with optional weight decay. The rank of $\Phi$ is at most $r$. At the start, layer $l$ is $\varepsilon_l$ times an orthogonal matrix. The scale may differ from layer to layer (Section 2.1).

**Theorem 2.1.** If $d > 2r$, then at every step $t$ and for every layer $l$

$$W^{(l)}_t = U^{(l)} \begin{pmatrix} Z^{(l)}_t & 0 \\ 0 & \rho^{(l)}_t I_{d-2r} \end{pmatrix} V^{(l)\top} .$$

The orthogonal matrices $U^{(l)}$ and $V^{(l)}$ depend only on the start and on $\Phi$. They do not change during training. Only the block $Z^{(l)}_t$ of size $2r \times 2r$ and the single number $\rho^{(l)}_t$ change. The statement is exact, and it has no condition on the learning rate. The block has the same size for every $d$ and every $L$.

- The number $\rho^{(l)}_t$ follows an explicit recursion that does not contain $\Phi$ (Eq. 6). If all layers start at the same scale $\varepsilon \le 1$ and the learning rate is at most $1/(\lambda + \varepsilon)$, it is at most $\varepsilon (1-\eta\lambda)^t$ (Lemma E.2). So it stays small after a small start, and it goes to zero under weight decay.
- **Proposition 2.2.** Gradient descent can be run on the blocks alone. The product that results differs from the product of the full matrices by at most $(d-2r) \prod_l \varepsilon_l^2$ in squared Frobenius norm, at every step. The blocks have $4Lr^2$ entries in place of $Ld^2$ (Section 2.3).
- When only some entries of the target are observed, blocks with fixed outer factors do not follow the full model. In the experiments they do once the outer factors are trained too, at a smaller learning rate (Section 3, Figure 5).
- In an experiment, the language model BERT is fine-tuned with a product of three matrices added to each weight matrix. The updates have very low rank and stay approximately in the same subspace (Section 4.1, Figure 1). The paper builds a method on this, called Deep LoRA. With few training examples it does better than the usual low-rank method, which has two factors (Section 4.2, Table 1).

## Limits

- Theorem 2.1 is for products of square matrices, squared error on all entries of the target, and an orthogonal start. The authors assume this start "for ease of analysis" and believe that the results could hold for any small start (Section 2.1).
- Nothing is proved for nonlinear networks. The authors sketch an idea for them and leave it as future work (Section 5).
- The proof of Proposition 2.2 uses that no $\rho^{(l)}_t$ becomes larger in size than $\varepsilon_l$ (Appendix E.3). By Eq. 6 this needs a learning rate that is not too large, which the proposition does not say.
- For partly observed targets and for language models the paper has experiments and no theorem.
- The theorem is about gradient descent in discrete steps. The paper states no version in continuous time.

> [!notation]
> - $\Phi$ — the target matrix, of size $d \times d$.
> - $r$ — an upper bound on the rank of $\Phi$.
> - $\varepsilon_l$ — the scale of layer $l$ at the start, a positive number. It is written $\varepsilon$ if it is the same in all layers.
> - $U^{(l)}$, $V^{(l)}$ — orthogonal matrices of size $d \times d$ for layer $l$, fixed during training.
> - $Z^{(l)}_t$ — the block of layer $l$ that is trained, of size $2r \times 2r$, at step $t$.
> - $\rho^{(l)}_t$ — the number that multiplies the identity in layer $l$ at step $t$.
