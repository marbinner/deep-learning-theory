---
type: open-problem
summary: "How does overlap between the keys of factual associations limit the number of edits a layer can retain?"
home: "[[Open problems]]"
prerequisites: ["[[Factual recall and model editing]]"]
status: open
review: draft
---

> [!open]
> For a transformer feed-forward layer read as a linear associative memory, and a sequence of [[rank-one model editing|rank-one edits]] of [[factual association]]s into it, is there a quantity of the key geometry — the distribution of the normalized whitening-space inner products between the stored and the edited keys — that decides how many edits the layer retains before the interference they leave exceeds a fixed tolerance, and how does that number scale with the dimension of the key space and with the overlap?

## The question

No source states this question as a conjecture with a precise form; what follows is the question the sources leave — [[hu2025knowledge]], [[schlag2021linear]], [[gupta2024model]], [[hase2023does]], [[meng2023mass]] and [[lee2026linear]] — stated so that an answer could be recognized. The setting is fixed by the sources that come closest: one [[Transformer feed-forward layer as a key-value memory|feed-forward layer]] of a pretrained language model, read as the linear associative memory that [[rank-one model editing]] updates; a stream of edits, each inserting one [[factual association]] with its key taken from the subject's representation; and a tolerance — the amount of change in the values paired with the untouched keys that still counts as retaining them. The question is what in the key geometry decides how many edits the layer absorbs before the change passes the tolerance.

Two candidate answers are already in hand, and they pull in different directions. [[Overlapping keys make sequential edits interfere in proportion to their normalized inner product]], derived in [[hu2025knowledge]], says the interference of the edits is a sum of the normalized whitening-space inner products of each edit key with each untouched key, times the edit residuals: the geometry of the keys, not their count alone, sets the interference. [[Associations exceed the key-space dimension]], argued in [[schlag2021linear]] from the tensor-product representation theory it cites, says that once more associations are stored than the key space has dimensions, orthogonality is impossible and retrieval mixes values: the count sets the geometry. A solution would have to say how these two fit together — whether the distribution of the interference coefficients, or a summary of it such as its tail, predicts the number of retained edits, and how that number scales with the key dimension, with the number of stored associations, and with the overlap. The sources do not report a bound of any of these forms, and this page writes none: the question is open in the sense that no source answers it.

## What is known

The partial results — [[hu2025knowledge]], [[schlag2021linear]], [[gupta2024model]], [[hase2023does]], [[meng2023mass]] and [[lee2026linear]] — say that the keys overlap, that the overlap causes interference in the editing update, and that competition over a shared state degrades recall in the linear-attention layers. This page reads the editing interference and the linear-attention recall loss as one competition; no source states they are the same phenomenon.

- The keys of trained models overlap. [[Keys of distinct factual associations overlap in the whitening space]] collects the measurement: in every layer of every model the source studied — GPT-2 Small, Medium and Large, GPT-J, Pythia-1B, 2.8B and 6.9B, Llama-2-7B and 13B, Llama-3-8B and Llama-3.1-8B — the matrix of pairwise normalized whitening-space inner products of the 128 sampled CounterFact items has non-zero off-diagonal entries, with a zero-mean, heavy-tailed, high-kurtosis distribution ([[hu2025knowledge]]). Kurtosis rises with model size within a family, which the source reads as weaker superposition: larger models tend to store knowledge more orthogonally and interfere less; earlier layers interfere less than later ones ([[hu2025knowledge]], "Scaling Law for Superposition").
- The overlap is what makes sequential edits interfere.

![[Overlapping keys make sequential edits interfere in proportion to their normalized inner product]]

The interference of the $n$ edits on one untouched association is the sum over the edits of the interference coefficient times the edit residual, and lossless editing needs every coefficient to vanish. The derivation is exact for the closed-form update; the source's appendix experiment shows the accumulation on GPT-J edited with ROME: confidence in untouched knowledge falls until the model forgets it ([[hu2025knowledge]], Appendix H).

- The overlap is what the count forces once associations exceed the key dimension, as [[schlag2021linear]] argues.

![[A linear attention layer retrieves mixed values once it stores more associations than its keys have dimensions]]

With keys in a space of dimension $d_{\text{dot}}$, there cannot be more than $d_{\text{dot}}$ orthogonal vectors, so a store that holds more associations than that must mix values on retrieval ([[schlag2021linear]], Section 4.1). The argument is about what the count forces, not a bound on the error, and it is stated for the additive write of the linear attention layer.

- Sequential editing of a transformer forgets, in two phases, as [[gupta2024model]] measures.

![[Sequential model editing leads to gradual and catastrophic forgetting]]

ROME, applied one fact at a time to GPT-J and GPT-2 XL, first forgets edited facts and downstream ability gradually, then abruptly at an inflection point where the distance between the edited weights and their original values spikes; MEMIT, applied one fact at a time on GPT-J, shows the same two phases, with the catastrophic phase beginning after approximately 1,400 edits in the run reported ([[gupta2024model]]). The paper reports that the weight distance grows and then spikes at the inflection point, and reports no quantity that predicts it.

- Competition over a shared state is measurable in linear attention, where the state is shared by construction, as [[lee2026linear]] intervenes on.

![[Aligned write keys erode the target margin of linear attention state]]

In pretrained GLA and GDN models, raising the number of stored associations from $1$ to $16$ at fixed sequence length lowers recall by roughly 30–40 points, and aligning a later write key with a target's write-key direction lowers the target's margin by 0.27–0.44 logits where orthogonalizing it does not ([[lee2026linear]], Section 4.2): interference is shaped by the geometry of the competing write, not by the load alone.

- Where to edit is not where the fact is, as [[hase2023does]] finds.

![[Causal localization does not predict where a factual edit succeeds]]

On 652 CounterFact facts in GPT-J, the choice of edit layer explains 94.7% of the variance of the rewrite score while the [[causal tracing]] effect explains 0.1% of it once the layer is known ([[hase2023does]]). This page reads the result as bearing on the capacity question: the capacity of the layer that is edited is what the question is about, and the sources give no rule for choosing that layer.

- One batch is not the same as a sequence, as [[meng2023mass]] shows.

![[MEMIT edits ten thousand factual associations at once]]

MEMIT inserts 10,000 associations into GPT-J and GPT-NeoX in a single least-squares batch, scoring 85.8 on CounterFact in GPT-J and 82.0 on CounterFact in GPT-NeoX ([[meng2023mass]], Table 2). The batch update solves for all the new associations at once; what it retains afterwards, under further sequential edits, is not reported.

The settings differ across these results, and this page reads that spread as the shape of the gap: the interference derivation, the overlap measurement, the sequential-forgetting result and the layer-choice result are about the transformer feed-forward layer ([[hu2025knowledge]], [[gupta2024model]], [[hase2023does]], [[meng2023mass]]), while the mixed-value retrieval and the margin erosion are about the recurrent state of a linear attention layer ([[schlag2021linear]], [[lee2026linear]]). No result connects the geometry of the keys to a number of retained edits in any of them.

## What a solution would have to show

A solution would have to give the number of edits a layer retains as a function of quantities that can be measured before the edits are applied. Concretely, from the sources in hand — [[hu2025knowledge]], [[schlag2021linear]], [[gupta2024model]], [[meng2023mass]] and [[lee2026linear]]:

- A statement in the setting of [[Overlapping keys make sequential edits interfere in proportion to their normalized inner product]]: given the distribution of the interference coefficients between the keys already stored and the keys of the edits to come, a bound or a formula for the number of edits after which the change in the untouched keys passes a fixed tolerance. The derivation already gives the interference as a sum of coefficients times the residuals; what is missing is a bound on that sum in terms of a summary of the coefficient distribution — for instance its tail — and the tolerance has to be fixed by something other than the derivation itself.
- The scaling the measurement suggests: [[hu2025knowledge]] finds that kurtosis of the coefficient distribution rises with model size. This page conjectures that the number of retained edits should rise with the orthogonality of the keys; the source reports neither a number of retained edits nor a link between kurtosis and any such number. A solution would have to relate the two, and say what happens when the number of edits passes the point where the count forces overlap ([[Associations exceed the key-space dimension]]) rather than staying below it.
- A measurement that could falsify it: the interference sum is linear in the residuals, so the size of the edits should matter in a way a number of edits alone does not predict. [[Aligned write keys erode the target margin of linear attention state]] bears on this in the linear-attention setting — an aligned write key erodes a target's margin where an orthogonal one does not — and the same test on the feed-forward layer, varying the overlap of the edit keys at a fixed count, is what the transformer setting lacks.
- What the results above leave out: no source reports the number of retained edits as a function of anything; the inflection point of [[Sequential model editing leads to gradual and catastrophic forgetting]] is reported without a predictor; the batched update of [[MEMIT edits ten thousand factual associations at once]] is not followed by sequential edits; and the load experiments of [[lee2026linear]] stop at 1.3B parameters and at loads of 32 associations, though a read-path screen extends to 7B and 13B checkpoints in its Appendix E.2.

## Approaches tried

- **Read the editing update as a memory and derive its failure.** [[hu2025knowledge]] extends the closed-form update of [[rank-one model editing]] to a sequence of edits and derives the interference term and its coefficient; it measures the coefficient in eleven models of six families and connects it to [[superposition]]. It stopped short of a bound: the interference is a sum, and no source says when the sum passes a tolerance.
- **Count the associations against the key dimension.** [[schlag2021linear]] argues that a store of additive outer products cannot hold more orthogonal keys than its dimension, so beyond that count retrieval mixes values. The argument fixes why overlap must exist; it gives no error bound and says nothing about which keys overlap.
- **Edit sequentially and watch the model forget.** [[gupta2024model]] establishes the two phases of forgetting and the spike in the weight distance at the inflection point, and [[meng2023mass]] shows that a single batch scales to 10,000 edits on an unedited model. Neither connects the forgetting to the geometry of the keys, and neither follows a large batch with a sequence of further edits.
- **Intervene on the shared state.** [[lee2026linear]] separates load from geometry in pretrained linear attention: load degrades recall, and an aligned write key erodes a target's margin where an orthogonal one does not. It is causal evidence that overlap, not count alone, contributes to the degradation, but it is about the recurrent state of linear attention, not about the feed-forward memory that the editing methods update, and its load experiments stop at 1.3B parameters.
- **Choose the edit layer by localization.** [[hase2023does]] finds that causal localization does not predict where an edit succeeds, so the rule of choosing the edit layer from causal tracing does not identify the layer whose capacity is in question, and the choice of layer — and of its keys — is left without a measured basis.