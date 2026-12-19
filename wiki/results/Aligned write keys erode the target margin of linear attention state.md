---
type: result
summary: "In pretrained GLA and GDN models, raising stored associations from 1 to 16 at fixed sequence length lowers four-choice recall by roughly 30–40 points, and an aligned later write key lowers the target margin by 0.27–0.44 logits."
rigor: empirical
provenance: published
source: "[[lee2026linear]]"
locator: "Section 4.2, Figures 7 and 8"
unreported: [initialization, objective, algorithm]
about: ["[[Interference between similar keys]]"]
models: []
architectures: ["[[Transformers]]"]
review: draft
---

In the fixed-size recurrent state of a [[Linear attention model (definition)|linear attention]] layer, the contributions of all past positions coexist in one state matrix. On controlled associative-recall tasks with natural-text context, [[lee2026linear]] report in pretrained Gated Linear Attention (GLA) and Gated DeltaNet (GDN) models of 340M parameters that raising the number $N$ of active associations from $1$ to $16$ at fixed sequence length lowers four-choice recall by roughly 30–40 percentage points in GLA-340M and GDN-340M, while extending the fact-to-query distance from 128 to 1024 tokens at fixed $N=4$ causes only a modest decline. A causal intervention isolates the geometry of the competing write: aligning the write key of a later distractor with the write-key direction of a target fact, at the same norm and with the rest of the update unchanged, lowers the target's logit margin by about 0.27–0.44 logits across the tested loads, whereas orthogonalizing that key against the target direction has little mean effect. Recall and targeted editability both fall as $N$ grows to 32, in the 340M models down to roughly 47–60% recall, while collateral damage to non-target facts does not track recall and targeted editability: both GDN models stay below a 2% non-target break rate through $N=32$, whereas GLA-340M exceeds a 5% criterion from low load. The finding is the source's within the tested regime; it does not give a capacity formula.

```quote
Memory load has a substantially larger effect than elapsed context alone. At fixed sequence length, increasing the number of active associations from $K=1$ to $K=16$ reduces recall by roughly 30–40 percentage points in GLA-340M and GDN-340M. By contrast, extending the fact-to-query distance from 128 to 1024 tokens at fixed $K=4$ causes only a modest decline (Figure 7(a–b)). This contrast suggests that recall degradation in the tested regime is driven more by competition within the shared state than by passive loss over distance.

We then test whether this competition depends on the geometry of later writes. For a later distractor, we align its write key with the target direction while preserving its norm and leaving the remaining update unchanged. Alignment lowers the target margin by about 0.27–0.44 logits across tested loads, whereas orthogonalization and control-component alignment have little mean effect (Figure 7(c)). Thus, interference is not determined by memory load alone: later writes that overlap with the target direction can directly disrupt its contribution to the shared state.
```

> [!notation]
> - $N$ — the number of key-value associations stored in the recurrent state at once; the source writes it `K`.

## Method

The source builds contexts of one or more key-value associations embedded in source-disjoint WikiText-103 passages, and evaluates four-choice recall among balanced candidate values by conditional likelihood. The load experiments vary $N$ at fixed sequence length, and the distance experiments vary the fact-to-query gap at fixed $N=4$; the alignment experiment replaces a later distractor's write key with a version aligned with, or orthogonalized against, the target's write-key direction at preserved norm. The models are pretrained GLA-340M, GDN-340M and GDN-1.3B checkpoints, with development and confirmation on disjoint source passages. No further fine-tuning is applied to any checkpoint.

## Remarks

- The result measures behaviour in pretrained models, not a theorem: the numbers are point estimates of the source's experiments, with source-bootstrap confidence intervals, and they hold for the tested checkpoints and loads.
- Collateral damage does not track the other two failure modes: the gated delta rule of [[Gated DeltaNet]] keeps the non-target break rate below 2% through $N=32$ where gated linear attention exceeds a 5% criterion from low load. The source offers the update rule as one possible explanation, not a settled one: the delta rule writes a correction relative to the content already associated with the current key direction, which may suppress some accumulated cross-talk and help preserve selectivity under load.
- The source does not report a bound relating $N$ to the state's key dimension. Its load and alignment experiments stop at the 1.3B-parameter checkpoints, though Appendix E.2 extends a read-path concentration screen to GLA-7B, RWKV7-2.9B and RWKV7-13.3B checkpoints.
- The `models` line of this note names no page. The hub `Model systems` plans one called [[Associative recall task]], described as recalling the value paired with a key earlier in the sequence; this is the task the source's primary evaluation runs, but the planned page is not written, and whether the source's multi-association contexts fall under it cannot yet be told from that page. The finding was observed in the fixed-size recurrent state of [[Gated linear attention]] and [[Gated DeltaNet]] checkpoints (GLA-340M, GDN-340M, GDN-1.3B) on controlled associative recall, which is what the statement and the `architectures` line record.
- On [[Interference between similar keys]]: in the fixed-size state of pretrained GLA and GDN models on controlled associative recall, the source reports that at fixed sequence length recall falls roughly 30–40 points as the number of active associations grows from $1$ to $16$, while growing the fact-to-query distance from 128 to 1024 tokens at fixed $N=4$ causes only a modest decline, and that a causal intervention — aligning a later write key with the target's write-key direction — lowers the target's margin by about 0.27–0.44 logits across the tested loads while orthogonalizing it has little mean effect. The source does not vary the number of attributes a distractor shares with the requested key and does not grow the context length at a fixed similarity structure, so this measures load and write-key geometry, not the growth law the open problem asks for.