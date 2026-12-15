---
type: result
summary: "With PaLM 2-S* fine-tuned to revise answers, sampling revisions in sequence outperforms drawing the same number of independent samples in parallel on MATH, under both verifier and majority selection."
rigor: empirical
provenance: published
source: "[[snell2024scaling]]"
locator: "Section 6.1, Figure 6"
assumes: ["[[Pass-fail problems]]", "[[Problems from the MATH test split]]", "[[Sequential revisions of a language model]]", "[[Repeated sampling from a language model]]", "[[Fixed comparison budget of sequential revisions and parallel samples]]"]
unreported: [initialization, objective]
architectures: ["[[Transformers]]"]
about: ["[[Test-time compute scaling]]", "[[Depth versus breadth of reasoning]]"]
review: draft
---

On the 500 test problems of MATH with a PaLM 2-S* model fine-tuned to revise its answers, [[Sequential revisions of a language model|sampling revisions in sequence]] outperforms [[Repeated sampling from a language model|sampling the same number of attempts in parallel]] when both are given the same generation budget and the answer is selected either by the verifier or by [[Majority voting|majority voting]]. The comparison is made with the revision model on both sides: the parallel side draws independent initial answers from the revision model, and the sequential side draws revisions conditioned on earlier attempts.

```quote
To test the efficacy of modifying the proposal distribution via revisions, we setup an even comparison between the performance of sampling N revisions in sequence and sampling N attempts at a question in parallel. We see in Figure 6 (right), that with both the verifier-based and majority-based selection mechanisms sampling solutions in sequence outperforms sampling them in parallel.
```

## Method

The revision model is PaLM 2-S* fine-tuned on trajectories of incorrect answers followed by a correct answer, constructed from 64 parallel samples per problem and including up to four incorrect answers in context (Section 6.1). At inference, longer revision chains are sampled by keeping the four most recent revised responses. Figure 6 compares generating N initial answers in parallel from that model with generating N revisions sequentially, using either an outcome reward model (ORM) verifier trained for the revision model or majority voting to select an answer (Section 6.1, Figure 6; Appendix I).

## Remarks

- The paper reports that around 38% of correct answers are turned into incorrect ones by a naive revision step, which is why it selects among the sequence of revisions using a verifier or majority voting (Section 6.1).
- The revision model is trained for the revision procedure, and Figure 6 compares two ways of sampling from that same model; the result does not say what a base model without revision fine-tuning would do.
- The paper suggests, as a possible explanation rather than a demonstrated attribution, that parallel sampling may explore different high-level approaches while sequential revisions may locally refine an answer that is already somewhat on the right track (Section 6.2).
