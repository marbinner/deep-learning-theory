---
type: result
summary: On CounterFact, ROME inserts a counterfactual association into GPT-2 XL and GPT-J with an editing score of 89.2 and 91.5, while fine-tuning, constrained fine-tuning, MEND and the Knowledge Editor fail on generalization or on specificity.
rigor: empirical
provenance: published
source: "[[meng2022locating]]"
locator: "Abstract; Section 3.4 and Table 4"
assumes: ["[[CounterFact]]", "[[Rank-one model editing]]", "[[Causal language modeling on natural text]]"]
unreported: [initialization, regime]
architectures: ["[[Transformers]]"]
quantity: ["[[Editing score]]"]
review: draft
---

On the CounterFact dataset, [[rank-one model editing]] is applied to GPT-2 XL (1.5B) and GPT-J (6B) at the last subject token of a middle layer. Its [[editing score]] is 89.2 in GPT-2 XL and 91.5 in GPT-J. In GPT-2 XL the other methods score 66.9 (constrained fine-tuning), 65.1 (fine-tuning), 57.9 (MEND) and 52.2 (the Knowledge Editor); in GPT-J they score 68.7 for constrained fine-tuning, 63.2 for MEND and 25.5 for fine-tuning, and the Knowledge Editor is not reported for GPT-J.

The components of the score in GPT-2 XL are efficacy 100.0%, paraphrase success 96.4% and neighbourhood success 75.4%; in GPT-J they are 99.9%, 99.1% and 78.9%. The paper reports that every method other than ROME fails on generalization, on specificity, or on both: fine-tuning reaches high efficacy and paraphrase but makes mistakes on most neighbouring subjects, constrained fine-tuning keeps specificity but fails to generalize, and the hypernetwork editors regurgitate the target word.

```quote
We also evaluate ROME on a new dataset of difficult counterfactual assertions, on which it simultaneously maintains both specificity and generalization, whereas other methods sacrifice one or another.
```

## Method

Each edit is evaluated on the record's rewriting prompt, on two paraphrase prompts and on ten prompts about neighbouring subjects that share the relation. The editing score is the harmonic mean of the efficacy, paraphrase and neighbourhood scores, and the paper reports 95% confidence intervals over 7,500 GPT-2 XL records and 2,000 GPT-J records. The paper also reports a human evaluation in which 15 volunteers rate ROME as 1.8 times more likely than constrained fine-tuning to be consistent with the inserted fact, and 1.3 times less likely to be more fluent.

## Remarks

The result is for one edit at a time. The paper says that ROME is a tool for understanding how facts are stored, not a method for large-scale editing, and that an edited model will guess plausible new facts that may be false. [[gupta2024model]] reports that applying ROME repeatedly at scale leads to gradual and catastrophic forgetting, and [[hase2023does]] finds that the tracing effect does not predict edit success.
