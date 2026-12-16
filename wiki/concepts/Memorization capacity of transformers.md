---
type: concept
summary: "How many associations between sequences and labels attention layers can store, by the number of parameters."
home: "[[Expressivity]]"
prerequisites: ["[[Memorization capacity]]", "[[Transformers]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> The memorization capacity of a transformer is how many arbitrary sequence-label associations it can fit exactly; for a single attention layer it grows linearly with the number of heads and with the smaller of context length and head dimension under linear-independence assumptions, while for a transformer that remembers next-token labels the number of parameters needed is of square-root order in the number of examples in the settings these theorems state.

**Memorization capacity of transformers** is the study of how many arbitrary associations between sequences and labels a transformer of a given size can represent exactly, and how the size it needs grows with the number of examples, the sequence length and the number of attention heads. It is the transformer counterpart of the general question of [[Memorization capacity]] for feed-forward networks: a model that can fit any labelling of a finite sample, regardless of whether that labelling carries any signal. The results surveyed here are about the existence of weights that fit the data, and they divide by what is held fixed: [[mahdavi2024memorization]] study a single multi-head attention layer that maps a context and a query to a label, [[dana2024memorization]] study a one-layer attention-only language transformer that predicts a next token, and [[kajitsuka2025optimal]] study a full transformer that predicts the last token of a sequence or every token of a sequence.

> [!notation]
> - $h$ — the number of heads of a multi-head attention layer.
> - $T$ — the length of an input sequence: the context length of one input example.
> - $E$ — the head dimension of a multi-head attention layer.
> - $r$ — the bound on the Euclidean norm of each token; a positive number, at least one in the theorem that uses this condition.
> - $\delta$ — the minimum Euclidean distance between two non-equal tokens; a positive number at most one in the theorem that uses this condition.

## Intuition

An attention layer turns a context of tokens into a weighted average: each head forms one coefficient vector by a softmax over the context and writes a linear map of the weighted context into the output. The capacity of one layer is therefore a statement about the rank of the matrix whose rows are the head outputs on the training examples, one row per example. If that matrix has full row rank, a linear system on the value, output and readout weights sets every example's output to its label.

Two properties of this mechanism set the capacity. The softmax can be saturated, so one head can be made to attend to a chosen token of one example while its coefficients on another example stay approximately fixed; each head can then be given a fresh set of examples to separate. The context tokens and the query vectors must contain enough linearly independent directions to do this, which is why the linear-independence assumptions of [[mahdavi2024memorization]] replace the stronger general-position assumption of earlier memorization bounds.

When the model is a transformer over token sequences rather than one attention layer, the same two questions appear in a different form. Tokens with the same value may need different labels in different sequences, so the self-attention layer must use the context to tell the sequences apart, while the feed-forward layers must map each token's context identifier to its label. [[kajitsuka2025optimal]] separate these roles and show that a single self-attention layer used only as averaging already suffices to distinguish sequences, leaving the feed-forward layers' capacity as the bottleneck for predicting every token of a sequence.

## The smallest model that shows it

The smallest setting is one attention head of head dimension $E$ over a context of $T$ tokens. [[mahdavi2024memorization]] prove that, when $T<d$, it memorizes up to $\min(T,E)$ examples when the query vectors have Kruskal rank at least $T$ and each context matrix has full rank ([[A single multi-head attention layer memorizes linearly many examples per head]], with one head). Each extra head adds $\min(T,E)-1$ more examples, so with $h$ heads a single layer can memorize at least $h(\min(T,E)-1)+1$ examples. The source also shows that when all contexts are shared and the head dimension is at least the context length the rank bound $h(T-1)+1$ is tight, and when a single one-token context is shared across all examples the output of the layer is identical for every example, so the capacity is one however wide the layer is (Proposition 2 of [[mahdavi2024memorization]]).

The special case in which the head dimension equals the embedding dimension and the output is a scalar shows the dependence on parameters directly: parameters of order $hd^2$ memorize $\Omega(hT)$ examples ([[A single attention layer with quadratically many parameters memorizes linearly many examples]]). The exponent two in the parameter count comes from the key and query projections of each head on a $d$-dimensional embedding, while the number of examples memorized grows only linearly in the number of heads and the context length.

For a language model, the analogous smallest model is a one-layer attention-only transformer with embedding dimension 2, $h$ heads and head dimension $E$. Under the unique next-token condition it memorizes at least $hE+2$ associations ([[A one-layer attention-only transformer memorizes linearly many associations per head]]), without requiring the context length to be smaller than the embedding dimension. [[dana2024memorization]] obtain this by using the whole attention layer's expressivity rather than only the attention patterns, which removes the context-size restriction of the earlier attention-layer bound.

## Formal statement

The model of the single-layer results is the following.

![[Single-layer multi-head attention model (definition)]]

Its two data assumptions are separate conditions, one on the queries across examples and one on each context.

![[Query vectors have Kruskal rank at least the context length]]

![[Each context matrix has full row rank]]

The theorem and its corollary also hold in the regime where the context length is smaller than the embedding dimension.

![[Context length is smaller than the embedding dimension]]

The main capacity theorem for one attention layer is [[A single multi-head attention layer memorizes linearly many examples per head]].

![[A single multi-head attention layer memorizes linearly many examples per head]]

The parameter-count consequence for the standard setting of the paper is the corollary below.

![[A single attention layer with quadratically many parameters memorizes linearly many examples]]

The results for a full transformer concern sequences of tokens. [[kajitsuka2025optimal]] state them under token-wise separation of the tokens, consistency of labels under permutations, and polynomial growth of the sequence length, the number of classes and $r/\delta$.

![[Token-wise separated sequences]]

![[Consistently labeled sequences]]

![[Polynomial sequence length and separation]]

![[Transformer with residual attention and feed-forward blocks (definition)]]

The next-token upper bound is the following theorem of [[kajitsuka2025optimal]].

![[A transformer of width 14 memorizes next-token labels with square-root many parameters]]

The matching lower bound for the next-token setting constructs a family of constant-token sequences.

![[Constant-token input sequences]]

![[Shattering constant-token sequences needs square-root many parameters]]

On the language-model side, the association task assumes that each sequence has a unique next token.

![[Unique next token for every sequence]]

![[A one-layer attention-only transformer memorizes linearly many associations per head]]

## Evidence and limits

All the results above are theorems about the existence of a parameter setting that fits the data; they give weights or count the parameters any weights would need, and none of them states that gradient descent or another training algorithm finds those weights. [[mahdavi2024memorization]] state this explicitly for its synthetic experiments and caution that optimization limits what the experiments measure (Appendix A).

The conditions are what separate the results. The single-layer bound of [[mahdavi2024memorization]] assumes a context length smaller than the embedding dimension and two linear-independence conditions on the data; the source motivates the context condition by positional encodings that are full rank, and the query condition by mixing in one attention layer (Section 4.4). [[dana2024memorization]] state that in the language setting their proof removes the context-size limitation and improves the association count from $h(E-1)+1$ to $hE+d$ (and Corollary 1 gives $hE+2$ for embedding dimension 2 under the unique next-token condition) (Section 7). The bounds of [[kajitsuka2025optimal]] require the tokens to come from a separated finite set and the sequence length, number of classes and $r/\delta$ (the token-norm bound divided by the minimum separation) to grow at most polynomially with the number of examples; the lower bound of their Theorem 4.2 is proved for constant-token sequences, and the sequence-to-sequence lower bound of Theorem 4.3 is proved for hardmax attention. The source leaves open whether softmax attention needs $\Omega(\sqrt{nT})$ parameters in the sequence-to-sequence setting (Section 4.3, Open Problem).

The papers also impose different structural restrictions. The model of [[mahdavi2024memorization]] is one attention layer with no feed-forward block; its theorem extends to a skip connection (Remark 2), and the paper leaves general upper bounds for multi-layer attention and sequence-to-sequence learning as open questions (Section 6). The transformer of [[kajitsuka2025optimal]] has residual attention and feed-forward blocks and predicts one label per sequence; its sequence-to-sequence result needs $\tilde O(\sqrt{nT})$ parameters, with the feed-forward layers rather than self-attention identified as the bottleneck (Section 4.3). The model of [[dana2024memorization]] is attention-only with no MLP layers and is analyzed for one layer; its distribution-task bounds allow approximate memorization rather than exact association.

## Relation to other ideas

- [[Memorization capacity]] is the general question for feed-forward networks: a model class can fit any labelling of a finite sample once it has enough parameters, and the theorems here are its transformer-specific versions with explicit dependence on heads, context length and head dimension.
- [[Expressivity of transformers]] asks what functions a transformer can represent on a whole input space; this page asks the finite-sample question of how many input-label pairs it can fit exactly. Both are about representable functions rather than about what training finds.
- [[Attention-only transformer]] is the model class of the language-model result of [[dana2024memorization]], and [[Multi-head attention]] is the layer whose number of heads enters the capacity bound of [[mahdavi2024memorization]].
- [[Memorization of a dataset (definition)]] is the property that every theorem on this page establishes or bounds; the results here measure the size of the model needed to have it in the transformer setting.
- [[Memorization of random labels]] is the phenomenon that makes capacity relevant to generalization: a transformer that can fit arbitrary sequence labels can fit random ones, and a capacity theorem alone does not explain why training on real labels generalizes.
- [[VC dimension of neural networks]] and [[Storage capacity of the perceptron]] are classical capacity measures; the parameter-count bounds here are finer because they keep the dependence on the number of heads, the context length and the separation of the tokens explicit.
