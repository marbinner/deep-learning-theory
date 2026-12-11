---
type: result
summary: In the paper's transformer distillation runs, teachers of very different sizes and token budgets produce students of the same cross-entropy whenever their own cross-entropies are equal.
rigor: empirical
provenance: published
source: "[[busbridge2025distillationlaws]]"
locator: "Section 4.3, Figure 3b"
assumes: ["[[C4]]", "[[Next-token prediction on text]]", "[[Knowledge distillation (definition)]]"]
unreported: [initialization, algorithm]
architectures: ["[[Transformers]]"]
about: ["[[Distillation scaling laws]]"]
review: draft
---

In the paper's transformer distillation runs on the English subset of C4, the teacher's size and the number of tokens it is trained on determine the distilled student's cross-entropy only through the teacher cross-entropy $L_{\mathrm{T}}$ the teacher itself reaches: students distilled from teachers trained along an isoflop profile — every pair of teacher size and teacher tokens on the same compute budget — fall onto one smooth curve when the student's cross-entropy is plotted against $L_{\mathrm{T}}$ rather than against the teacher's compute, for each of the four student sizes of the protocol.

> [!notation]
> - $L_{\mathrm{T}}$ — the cross-entropy of the teacher under the data, itself estimated from the teacher's size and training tokens by the supervised scaling law.

```quote
We observe that contributions from teacher size $N_{T}$ and pretraining tokens $D_{T}$ are summarized by the teacher cross-entropy $L_{T}$. This can be seen from Figures 1 and 3b which contains the IsoFLOP Teacher/Fixed $\bm{M}$ Students of Figure 3, yet smooth dependence as a function of $L_{T}$ is observed.
```

## Method

The students of this protocol are fixed: four Chinchilla-optimal students of a tokens-per-parameter ratio of about 20 — 546 million, 975 million, 1.82 billion and 7.75 billion parameters (the paper's Figure 3a shows one of them; all four are in its Section E.4, Figure 38b). The teachers are varied along four isoflop profiles with compute budgets from $3 \times 10^{19}$ to $10^{21}$ floating-point operations, which couples each profile's teacher size and token count. For every run the teacher's own validation cross-entropy under the data is computed with the fitted supervised scaling law, and the student's cross-entropies are plotted against it. The runs, the models and the objective are those of [[The distilled student's cross-entropy follows a fitted law in the teacher's loss and the student's size|the distillation scaling law]].

## Remarks

- The paper's introduction states the finding as its second result: the teacher size and token count "determine the student cross-entropy only through the resulting teacher cross-entropy".
- The claim is about the students of these runs: it says that within this protocol the teacher acts through its own loss, and the fitting of the law builds it in by writing $L_S$ as a function of $L_T$. A different dataset, architecture or objective could break it, and the paper's limitations say its coefficients need not carry to other settings.
