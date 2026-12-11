---
type: concept
summary: "Reading an attention-only transformer as a sum of paths through the residual stream, with query-key and output-value circuits."
home: "[[Interpretability]]"
prerequisites: ["[[Transformers]]", "[[Attention mechanism]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> The logits of an attention-only transformer are a sum of end-to-end paths through its residual stream: a direct path, one path for each attention head and, at two layers, one path for each composition of two heads by value. Each head's path separates into a query-key circuit that decides where it attends and an output-value circuit that decides what it writes.

The **transformer circuits framework** is a rewriting of an attention-only transformer as a sum of paths through its residual stream, in which every path is a linear or bilinear function of tokens that can be read off the weights ([[elhage2021mathematical]]). It is the mathematical layer of the circuits programme: where [[Circuits and mechanistic interpretability]] asks which components carry a behaviour, this framework says what a component computes and how the components add up, and its account of induction heads is the case the later empirical work builds on. The framework is developed for toy models — decoder-only transformers with attention layers only, no MLP layers, no biases and no layer normalization, of zero, one or two layers — and its identities are exact there. It says much less about a full language model, and the source is explicit that MLP layers, which hold most of a transformer's parameters, are the part it understands least.

## Intuition

A transformer adds the output of every layer into one vector at each token position, the **residual stream**, and each layer reads that vector by a linear map and writes its result by adding another linear map ([[elhage2021mathematical]]). The stream therefore does no processing itself. It is a communication channel, and because it is a sum, a later layer can be connected directly to an earlier one by a *virtual weight*, the product of the earlier layer's output projection with the later layer's input projection, however many layers lie between them. A residual stream of $d_{\mathrm{model}}$ dimensions also gives the layers a limited bandwidth: each head writes to a subspace of it, and heads that write to different subspaces do not interact.

The second observation is that the heads of a layer are independent and additive. The usual description of a layer stacks the head outputs and multiplies them by one output matrix, but splitting that matrix into a block per head shows the same computation as multiplying each head's result by its own block and adding the results into the stream. A layer is therefore a sum of independent head outputs, not one entangled map.

The third observation is that a head moves information. Its attention pattern chooses the source position that a destination position reads from, and its output-value matrix chooses which subspace of the source is read and where it is written. The attention pattern is computed from the queries and keys alone, and the output-value matrix acts on each token vector alone; the two are separable, and in a one-layer model they can be studied as two matrices over tokens. That separation is what makes a head a token-to-token map and the model a sum of such maps ([[elhage2021mathematical]]).

## The smallest model that shows it

Take a one-layer attention-only transformer with a small vocabulary. Its logits at a position are the direct path term, a bigram table read from the embedding and unembedding, plus one term for each head. The term of a head can be read as a table of [[Skip-trigram|skip-trigrams]]: the head attends from the present token back to a source token, and copies information from the source that changes the logit of the token that follows the present one ([[elhage2021mathematical]]). Each entry is therefore indexed by three tokens, the source, the destination that attends to it and the output whose logit changes. The table is computed from the head's query-key and output-value circuits, without running the model.

![[A one-layer attention-only transformer is a bigram model plus skip-trigram models]]

This is the smallest model in which the framework's claims are exact. Every term of the logits is a linear or bilinear function of tokens; there is no nonlinearity left once the attention pattern of a head is fixed; and the whole model is a bigram model plus a finite number of tables. The source also shows the limit of the reading: the expanded tables are enormous and their entries are not independent, so the correspondence explains the weights without making them small. For a two-layer model the same expansion gains a term for each value composition of two heads; query and key composition enter the query-key circuits of the heads instead, and key composition is what makes an induction head possible.

## Formal statement

The objects of the framework come first. The residual stream is the sum of the embedding and the outputs of the earlier layers; in the model that the framework studies, every layer is an attention layer, with no MLP, biases or layer normalization.

![[Residual stream]]

![[Attention-only transformer]]

Each head is then split into two circuits: the query-key circuit, which gives the attention score of every pair of tokens, and the output-value circuit, which says how an attended token changes the logits.

![[Query-key circuit]]

![[Output-value circuit]]

The path expansion is the identity that turns these objects into the model's behaviour. It writes the logits as the direct path plus one term per head, and at two layers one term per value composition.

![[The logits of an attention-only transformer are a sum of paths]]

The expansion is useful because each term can be reasoned about on its own. With the attention patterns frozen at the values they take on one input, the logits become a linear function of the tokens, so the query-key circuits determine the patterns in a first pass and the output-value circuits determine the logits once the patterns are fixed.

![[Freezing the attention patterns makes the logits linear in the tokens]]

Two heads compose in one of three ways, named for the projection of the later head that reads what the earlier one wrote. Query and key composition change the attention pattern; value composition makes the pair act as one virtual head.

![[Attention-head composition]]

![[Virtual attention head]]

Composition is what a one-layer model cannot do. In a two-layer model, key composition with a previous-token head shifts the key of a head forward by one position, so that a query which matches the shifted key attends to the position after an earlier occurrence of the present token. That is the framework's account of an induction head.

![[Two-layer attention-only transformers implement induction heads by composition]]

## Evidence and limits

The framework's empirical case is a case study of one two-layer model. The heads the source identifies as induction heads have query-key and output-value eigenvalues at the extreme positive corner of its summary statistic, the signature the construction predicts; and ablating the paths through value composition, the virtual heads, changes the loss by little.

![[Induction heads have copying OV and matching QK circuits in a two-layer model]]

![[The virtual attention-head terms have little marginal effect in a two-layer model]]

- **The model class is narrow.** The framework is stated for attention-only, decoder-only transformers with no biases and no layer normalization, and the source analyses models of zero, one and two layers. MLP layers hold about two thirds of the parameters of a standard transformer, and the source calls its lack of traction on them a major weakness ([[elhage2021mathematical]], Where Does This Leave Us?).
- **The empirical findings are one model each.** The account of induction heads is checked against the weights of a single trained two-layer model, with the eigenvalue sign as a summary statistic. The source says a matrix can have positive eigenvalues and still decrease the logit of a token, so the statistic is evidence of copying and not a proof of it ([[elhage2021mathematical]], Detecting Copying Behavior); it reports no effect size and no second model (Checking the Mechanistic Theory).
- **The expansion is not a claim about training.** The path expansion is an identity for any weights. Which paths a trained model uses is a separate question, and the source checks it by ablation and by the eigenvalue statistic, not by the expansion alone.
- **The published composition diagram was corrected.** The source reports, after publication, that a bug in its linear-algebra library affected one diagram of attention-head composition in the two-layer model. The corrected diagram still shows key composition with the previous-token head, and adds composition with a head that attends to the last several tokens; the source says the interpretation of the section changes somewhat ([[elhage2021mathematical]], Correction: Attention Head Composition Diagram).
- **Layer normalization is folded in.** The source treats the division by a standard deviation as a reweighting of the paths that pass through a layer, so paths through different sets of layers are not directly comparable. The identities above are for the stream before that reweighting ([[elhage2021mathematical]], Technical Details).
- **No figure of this wiki plots the framework.** No interactive figure illustrates the path expansion or the two circuits, so this page shows none.
- **What the page does not cover.** The framework as stated here is the one- and two-layer case. The source describes how the expansion continues at greater depth and how MLP layers could be included, but those are programmes rather than results of the article.

## Relation to other ideas

**Circuits and mechanistic interpretability.** The framework reads the model as a sum of independent head terms, each with a query-key and an output-value circuit that can be read off the weights ([[elhage2021mathematical]]). [[Circuits and mechanistic interpretability]] records the empirical accounts that use this reading, including the circuit of attention heads behind indirect object identification and the induction-head work.

**Induction heads.** The construction above is the mechanism behind the [[Induction heads|induction head]]: a previous-token head writes the token before a position into its key, and a later head uses the shifted key to find where the present token occurred before. The framework's contribution is the account of why the pair of heads computes what it computes ([[elhage2021mathematical]]); the page [[Induction heads]] records the measurements of when the heads form in training and what removing them does ([[olsson2022induction]]).

**The attention mechanism.** The query-key and output-value circuits are a re-reading of the same attention layer, not a second mechanism: they are the two low-rank matrices that the query, key, value and output projections always form together ([[Attention mechanism]]).

**Superposition.** The framework treats the dimensions of the residual stream as bandwidth. A head reads and writes a subspace, and the source expects the demand for bandwidth to be high enough that layers communicate in superposition, with more computational dimensions than the stream has dimensions ([[elhage2021mathematical]], Subspaces and Residual Stream Bandwidth). The framework itself does not define superposition; [[Superposition]] is the setting in which the question is posed.

**The logit lens.** The framework multiplies out the weights that connect earlier states of the residual stream to the logits, where the [[Logit lens and tuned lens|logit lens]] applies the unembedding to an intermediate state. The source presents its path expansion as a continuation of that idea: having applied the unembedding early, one keeps pushing linearity back into the model ([[elhage2021mathematical]], The Logit Lens).