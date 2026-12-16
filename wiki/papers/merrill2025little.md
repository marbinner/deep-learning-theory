---
type: paper
title: "A Little Depth Goes a Long Way: The Expressive Power of Log-Depth Transformers"
authors: [William Merrill, Ashish Sabharwal]
year: 2025
venue: "NeurIPS 2025"
arxiv: "2503.03961"
summary: Shows that log-depth universal transformers recognize regular languages and graph connectivity, while fixed-depth polynomial-width transformers and logarithmic chain-of-thought steps remain in TC0.
review: draft
---

## What it shows

- For a regular language recognized by a nondeterministic or deterministic finite automaton with state set $Q$, there is a causally masked $(0,8,9)$-universal transformer with model dimension $O(|Q|^2)$ and feedforward width $O(2^{|Q|^4})$ for a nondeterministic automaton, or model dimension $O(|Q|\log|Q|)$ and feedforward width $O(2^{|Q|^2\log^2|Q|})$ for a deterministic one, that recognizes the language when unrolled to $\lceil\log_2 N\rceil$ depth on a string of length $N$ followed by an end marker (Theorem 1). The widths depend on the automaton, not on the input length.
- There is a $(17,2,1)$-universal transformer with both causal and unmasked heads, fixed model dimension and fixed feedforward width, that when unrolled $\lceil\log_2 N\rceil$ times solves directed or undirected graph connectivity on $N$ vertices, given the $N\times N$ adjacency matrix as $N^2$ binary tokens, $N^3$ padding tokens and the source and target vertices in unary (Theorem 2).
- A fixed-depth transformer whose width (model dimension or padding tokens) grows at most polynomially in $N$ and whose weights on input length $N$ are computable in logarithmic space is simulated in log-space-uniform $\mathsf{TC}^{0}$ (Theorem 3).
- Transformers with $O(\log N)$ chain-of-thought steps recognize only languages in log-space-uniform $\mathsf{TC}^{0}$ (Theorem 4).
- Corollaries 1.2 and 2.1 turn the log-depth constructions into bounds for fixed-depth transformers on bounded inputs: depth $L$ suffices for regular languages on strings of length at most $2^{(L-9)/4}+1$, and for connectivity on graphs with at most $2^{(L-20)/2}$ vertices.
- On the $A_5$ state-tracking task, training transformers of varying depth (width fixed at 512) and varying width (depth fixed at 6) yields the fit $L=4.8\log_2 N^\star-15.8$ with coefficient of determination 0.93 and $N^\star=7.2\log_2 m-41.7$ with coefficient 0.98, where $L$ is depth, $m$ is width and $N^\star$ is the maximum effective context length at 95% validation accuracy (Section 7, Figure 2).

> [!notation]
> - $Q$ — the finite state set of the automaton recognizing the regular language.
> - $N$ — the input sequence length, or the number of vertices of the input graph; the source writes it `n`.
> - $N^{\star}$ — the maximum token index at which validation accuracy reaches at least 95% in the $A_5$ experiment.
> - $\mathsf{L}$ — the class of functions computable by a Turing machine using logarithmic space.
> - $\mathsf{TC}^{0}$ — the languages decided by constant-depth polynomial-size threshold circuit families.
> - $A_5$ — the alternating group on five elements.
> - $q$ — the bit precision of the transformer's arithmetic; the source writes it `p`.
> - $c$ — the constant such that $q=c\log N$.

## Limits

- The universal transformers use averaging-hard (saturated) attention, masked pre-norm and $q$-precise arithmetic with $q=c\log N$; their parameters are rational (Definition 1 gives the embedding, unembedding, attention and feedforward matrices as maps between spaces of rational vectors), while the datatype of the values is left abstract beyond $p$-precise arithmetic for $p\geq c\log n$; they are idealized constructions, not claims that training finds them.
- Theorem 3 requires the weights for each input length to be computable in logarithmic space and the width to be at most polynomial; it does not rule out fixed-depth transformers with larger than polynomial width.
- The empirical results in Section 7 use non-universal transformers and a curriculum over sequence lengths up to a maximum power $2^i=128$ or $512$ (with accuracy measured at token indices up to $1024$), with best-per-configuration selection over runs from several seeds; the paper notes that the experiments in Section 7 were conducted with non-looped transformers, and that it would be interesting to evaluate how the depth requirements change if the transformer must re-use the same weights across layers.
- The paper does not establish that trained models match the exact depth coefficient of its uniform construction; the measured slope 4.8 lies between the non-uniform theoretical coefficient 4 and the uniform coefficient 8.
- The result for regular languages assumes the model is causally masked; the connectivity result uses both causal and unmasked heads.
