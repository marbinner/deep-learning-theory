---
type: paper
title: "Universal Approximation with Softmax Attention"
authors: [Jerry Yao-Chieh Hu, Hude Liu, Hong-Yu Chen, Weimin Wu, Han Liu]
year: 2025
arxiv: "2504.15956"
summary: Proves that softmax attention layers with linear maps are universal approximators of continuous sequence-to-sequence functions on compact domains, with error falling in the interpolation resolution and the number of heads.
review: draft
---

## What it shows

- A single-head self-attention layer followed by a linear transformation approximates every truncated linear model — a linear function truncated at two levels — to precision $O(1/n)$ in the sequence length, with a precision parameter larger than the sequence length and a large enough softmax temperature (Theorem 3.1). The proof casts attention as softmax-based selection among interpolation points of the output range.
- With $H$ heads, chosen as the precision parameter divided by $n-2$, the interpolation error of the same approximation falls to $O(1/(nH))$ (Theorem 3.2, Corollary 3.2.1), trading heads against per-head complexity.
- Two multi-head attention layers with linear connections approximate every continuous sequence-to-sequence function on a compact domain in $L_p$ (Theorem 3.3), and a single multi-head attention layer followed by a softmax does the same (Corollary 3.3.1); in the $L_\infty$ norm two layers suffice as well (Theorem D.1).
- Attention-only layers approximate in-context gradient descent: a multi-head self-attention with skip connections and linear layers computes one step of gradient descent on the empirical loss of a continuously differentiable loss function, to any accuracy (Theorem 4.1), extending the ReLU-attention result of Bai et al. (2024) to softmax attention. The paper's prose states the result for convex losses, and the detailed proof restricts the loss to be convex (Theorem E.8).
- Experiments on synthetic regression and sequence-to-sequence tasks show the predicted $O(1/p)$ and $O(1/H)$ error decay (Sections 5, Figures 2 and 4).

## Limits

- The constructions place linear transformations before and between attention layers; the sequence-wise linear map of the first theorem is dropped in the multi-head and sequence-to-sequence results, but linear connections remain part of every construction.
- The approximation is in $L_p$ over the input distribution (or $L_\infty$ in Appendix D); the rates are in the interpolation resolution $p$ and the number of heads $H$, with no rate in the smoothness of the target.
- The in-context gradient-descent result is an approximation of one step on a bounded input, for losses parametrized by $w^\top x_i$; it is a construction, not a claim about trained models.
