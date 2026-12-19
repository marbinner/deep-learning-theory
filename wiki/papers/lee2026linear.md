---
type: paper
title: "How Linear Attention Remembers"
authors: [Kichang Lee, JaeYeon Park, Songkuk Kim, JeongGil Ko]
year: 2026
venue: "arXiv preprint"
arxiv: "2609.33093"
summary: Traces with causal interventions how pretrained gated linear attention and gated delta networks write, retain and read facts in their fixed-size state, and shows that load and write-key overlap degrade recall and targeted editability.
review: draft
---

## What it shows

- Recurrent state of a linear attention layer is a shared memory, not a set of independent key-value slots: contributions of all past positions coexist in one state matrix, and the effect of earlier information on the output depends on how the query reads the state ([[lee2026linear]], Section 2.2, Eqns. (3)–(5)).
- In pretrained GLA-340M, GDN-340M and GDN-1.3B models, a fact's information enters the recurrent state through a concentrated, content-dependent write at the fact's own token and is later read through a concentrated query-time pathway of the same head; blocking that write lowers recall by 36–79 points and replacing it with a donor's write transfers the donor's answer in 68–90% of cases ([[lee2026linear]], Section 3.1).
- With four associations sharing one state, targeted donor edits still transfer (61–89%) and break non-target answers in only 0.4–1.4% of cases, yet the state difference of one fact projected onto the direction of another has a causal effect on the second fact's margin: selective recall coexists with cross-fact causal coupling ([[lee2026linear]], Section 3.3).
- Raising the memory load from $1$ to $16$ active associations at fixed sequence length lowers four-choice recall by roughly 30–40 percentage points in GLA-340M and GDN-340M, while extending the fact-to-query distance from 128 to 1024 tokens at fixed load of 4 causes only a modest decline: the source suggests that recall degradation in the tested regime is driven more by competition within the shared state than by passive loss over distance ([[lee2026linear]], Section 4.2).
- Aligning the write key of a later distractor with the target fact's write-key direction, at the same norm, lowers the target's margin by about 0.27–0.44 logits across tested loads, while orthogonalizing it has little mean effect: interference depends on the geometry of later writes, not on memory load alone ([[lee2026linear]], Section 4.2).
- As the load grows to 32, clean recall and targeted edit strength both fall (recall to roughly 47–60% in the 340M models), while collateral damage does not track them: both GDN models stay below a 2% non-target break rate, whereas GLA-340M exceeds a 5% criterion from low load onward ([[lee2026linear]], Section 4.2, Figure 8).
- In hybrid architectures that combine recurrent layers with full attention, the runtime substrate carrying the recalled identity shifts almost entirely to the full-attention KV state: recurrent-state replacement recovers under 1% of the donor effect where KV replacement recovers over 99% ([[lee2026linear]], Section 4.1).

## Limits

- The experiments are controlled associative-recall tasks on WikiText-103 passages, not free-form generation or long-context reasoning; the paper says so under Limitations.
- The pure-versus-hybrid comparison uses separately released checkpoints rather than controlled retraining, and identifies an architectural boundary rather than attributing the difference to particular replaced blocks.
- The concentrated pathways are interacting circuit components, not isolated memory locations; the paper warns against reading them as fact stores.
- The models are a limited set of pretrained GLA, GDN and hybrid checkpoints (340M, 1.3B, and Qwen3.5-4B and 9B), plus GLA-7B, RWKV7-2.9B and RWKV7-13.3B checkpoints in Appendix E.2 for a read-path concentration screen only; no larger model is evaluated on the load or alignment experiments.