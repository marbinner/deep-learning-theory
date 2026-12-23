---
type: paper
title: "The Law of Parsimony in Gradient Descent for Learning Deep Linear Networks"
authors: [Can Yaras, Peng Wang, Wei Hu, Zhihui Zhu, Laura Balzano, Qing Qu]
year: 2023
venue: "arXiv preprint"
arxiv: "2306.01154"
summary: "Proves that gradient descent on a deep linear network with whitened data and an orthogonal start changes each weight matrix only in a fixed block of twice the rank of the data's cross-correlation; the rest stays a multiple of the identity."
review: draft
---

## What it shows

- **Setting.** A linear network $W^{(L)}\cdots W^{(1)}x$ with $L\ge2$ layers is trained by gradient descent on the whole sample, with half the sum of the squared errors as the loss, learning rate $\eta$ and weight decay $\lambda\ge0$. All matrices except the last are square, so every hidden width equals the input dimension $d$. The inputs are whitened: $\sum_ix_ix_i^\top=I_d$ (Assumption 1). At the start each matrix is $\varepsilon$ times a matrix with orthonormal rows or columns. The cross-correlation of the labels and the inputs is $\Phi=\sum_iy_ix_i^\top$.
- **Theorem 1, Case 1.** Let the number of outputs be $d$ as well, and let $\Phi$ have rank $r$ with $d-2r>0$. Then there are orthogonal matrices $U_l$ and $V_l$ that do not depend on the step, with $V_{l+1}=U_l$, such that at every step $t\ge0$ and in every layer
$$W^{(l)}_t=U_l\begin{pmatrix}\tilde W^{(l)}_t&0\\0&\rho_t\,I_{d-2r}\end{pmatrix}V_l^\top.$$
The block $\tilde W^{(l)}_t$ has the size $2r\times2r$ and starts at $\varepsilon I_{2r}$. The number $\rho_t$ starts at $\varepsilon$ and follows $\rho_t=\rho_{t-1}\bigl(1-\eta\lambda-\eta\,\rho_{t-1}^{2(L-1)}\bigr)$.
- **Theorem 1, Case 2.** Let the number of outputs be $r$ with $d-2r>0$. Then the layers $1$ to $L-1$ have the same form, with $\rho_t=\varepsilon(1-\eta\lambda)^t$. The last matrix maps the directions outside the block to zero at every step (Lemma 2), so they do not reach the output.
- **Why it holds.** At the start there is a space of directions on which the gradients vanish (Case 2) or only shrink the weights (Case 1). Its dimension is at least $d-2r$. An orthogonal start multiplies all directions by the same $\varepsilon$, so singular vectors can be chosen in this space, and an induction over the steps shows that they stay singular vectors (Appendix B).
- **Training the blocks alone** (Section 4.1). In Case 1 the whole network is the product of the blocks plus a part of the size $\rho_t^L$. The authors leave out this part when $\varepsilon$ is small, and call the training of the blocks "almost equivalent" to that of the network. They add that this claim "may not possess complete rigor". The rank $r$ can be replaced by an upper bound of it for which the dimension outside the block is still positive.
- In their experiments on matrix completion, a network of the same small width with its own start needs more iterations than the blocks taken from the wide network.

## Limits

- The theorem is for linear networks. It has no version for a nonlinear activation.
- It needs whitened inputs, hidden widths equal to the input dimension, a start with orthonormal matrices of one common scale, and gradients of the whole sample. The authors write that the condition on the widths can potentially be relaxed, and that experiments suggest an approximate version for other well-conditioned inputs. Neither is proved.
- The blocks are found from $\Phi$ and the start of the wide network. For matrix completion, where only some entries are observed, the authors write that the outer factors do not stay fixed. They then train them too, with a small learning rate.
- The proof of Case 2 uses that the difference between the product of the matrices at the start and $\Phi$ has full rank. The theorem does not name this as an assumption.
- What is said here was read in version 1 on arXiv, of June 2023, the only one at the time: Sections 1 to 5 and Appendix B. The proofs of Theorem 2 and its corollary, on the separation of classes across the layers, were not read.

> [!notation]
> - $\varepsilon$ — the scale of the weight matrices at the start.
> - $\Phi$ — the cross-correlation $\sum_iy_ix_i^\top$ of the labels and the inputs.
> - $r$ — the rank of $\Phi$ in Case 1, and the number of outputs in Case 2.
> - $U_l$, $V_l$ — orthogonal matrices for layer $l$ that do not change in the training.
> - $\tilde W^{(l)}_t$ — the block of layer $l$ that is trained.
> - $\rho_t$ — the factor of the identity outside this block at step $t$. It is the same in all layers of the statement.
