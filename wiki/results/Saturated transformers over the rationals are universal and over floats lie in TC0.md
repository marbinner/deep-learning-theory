---
type: result
summary: Saturated transformers over the rationals with size-preserving internal functions recognize every formal language; over floats they are simulated by constant-depth threshold circuits and recognize only languages in TC^0.
rigor: proved
kind: theorem
provenance: published
source: "[[merrill2022saturated]]"
locator: "Theorems 1, 2 (informal), 3, 4 and 5"
assumes: ["[[Saturated transformer (definition)]]"]
independent-of: [data, target, initialization, objective, algorithm]
architectures: ["[[Transformers]]"]
about: ["[[Expressivity of transformers]]"]
review: draft
---

Let the internal functions of a [[Saturated transformer (definition)|saturated transformer]] — embedding, scoring and activation — be any size-preserving functions. Then over the rationals the transformer recognizes every formal language: the class `\mathsf{AHAT}(\mathbb{Q})` equals `\mathsf{ALL}` (Theorem 1) — the activation block may be any size-preserving function, in particular one that decides an arbitrary language, and the proof uses a one-layer transformer whose single head sums prime reciprocals; with positional embeddings computed in time linear in the sequence length the power is exactly that of the activation functions (Theorem 2, informal). Over floats the picture changes: a single uniform attention head recognizes the majority language, so the class `\mathsf{AHAT}(\mathbb{F})` is not contained in `\mathsf{AC}^{0}`, the class hard-attention transformers are known to sit in (Hao et al. 2022, as the source cites it; Theorem 3), but every value vector has $O(\log n)$ bits (Theorem 4, for any elementwise-size-preserving attention; Corollary 4.1 for a saturated transformer), sums of $n$ such floats are computable by constant-depth threshold circuits, and the whole transformer is simulated by one: `\mathsf{AHAT}(\mathbb{F}) \subseteq \mathsf{TC}^{0}` (Theorem 5, for the non-uniform class). The language recognized is decided by linear separability of the first value vector of the last layer.

```quote
With rational values and size-preserving internal functions, we will show saturated transformers can recognize any formal language, i.e., the class $\mathsf{ALL}=\{\mathcal{L}\mid\mathcal{L}\subseteq\{0,1\}^{*}\}$. [...] $\mathsf{AHAT}(\mathbb{Q})=\mathsf{ALL}$. [...] $\mathsf{AHAT}(\mathbb{F})\not\subseteq\mathsf{AC}^{0}$. [...] $\mathsf{AHAT}(\mathbb{F})\subseteq\mathsf{TC}^{0}$.
```

## Proof

Theorems 1, 2, 3, 4 and 5 of [[merrill2022saturated]]. The rational construction encodes the input by prime reciprocals, so that one uniform attention head recovers the whole string from the denominator of its sum, and an arbitrary activation block decides membership — the block is a function that decides an arbitrary language, and any function solving a decision problem is size-preserving. The float bounds go through the size of the values: size-preserving internal functions and elementwise-size-preserving attention keep every value within $O(\log n)$ bits (Theorem 4), and a constant-depth threshold circuit can simulate the attention sums (Lemma 3) and the feed-forward computations (Corollary 2.1), giving `\mathsf{AHAT}(\mathbb{F}) \subseteq \mathsf{TC}^{0}` (Theorem 5).

## Remarks

- The upper bound is for saturated attention over floats with size-preserving internal functions. Softmax attention is not covered: it computes the exponential, which is not guaranteed elementwise-size-preserving, and the paper says this prevents generalizing the technique to soft attention.
- The rational universality relies on a prime-reciprocal embedding and an arbitrary activation block; the paper itself calls the construction unrealistic and uses it to motivate the float setting, where the datatype is what changes. The activation block is a function that decides the language, and the paper notes that any function solving a decision problem is size-preserving — even uncomputable ones are admitted by the condition.
- With positional embeddings computed in time linear in the sequence length, the power of a saturated rational-valued transformer is exactly that of its activation functions, because the full input sequence can be pooled to a single position and the activation function used as an oracle over the whole input (Theorem 2, informal).
- Whether `\mathsf{TC}^{0}` contains all regular languages is open, so the bound does not settle which regular languages saturated transformers over floats recognize; it does place them beyond `\mathsf{AC}^{0}`, where hard-attention transformers are known to sit. The bound is for the non-uniform class: the paper leaves open whether saturated transformers also fall into uniform `\mathsf{TC}^{0}`.
- The result is about what a saturated transformer can recognize with the best internal functions, not about what a trained transformer does.
