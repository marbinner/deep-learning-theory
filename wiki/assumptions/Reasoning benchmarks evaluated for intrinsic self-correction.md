---
type: assumption
summary: "The evaluation uses GSM8K, CommonSenseQA and HotpotQA, three reasoning and question-answering benchmarks used in earlier self-correction work."
axis: data
source: "[[huang2023correct]]"
locator: "Section 3.1"
review: draft
---

The evaluation uses three benchmarks on which earlier self-correction work with oracle labels had reported improvements: GSM8K, a test set of 1,319 grade-school math word problems; CommonSenseQA, a set of multi-choice commonsense reasoning questions evaluated on its dev set of 1,221 questions; and HotpotQA, an open-domain multi-hop question answering set evaluated closed-book on the 100 questions of Shinn et al.

```quote
We use datasets where existing self-correction methods with oracle labels have demonstrated significant performance improvement, including
[...]
GSM8K (Cobbe et al., 2021): GSM8K comprises a test set of 1,319 linguistically diverse grade school math word problems, curated by human problem writers. There is a notable improvement of approximately 7% as evidenced by Kim et al. (2023) after self-correction.
[...]
CommonSenseQA (Talmor et al., 2019): This dataset offers a collection of multi-choice questions that test commonsense reasoning. An impressive increase of around 15% is showcased through the self-correction process, as demonstrated by Kim et al. (2023). Following Kojima et al. (2022); Kim et al. (2023), we utilize the dev set for our evaluation, which encompasses 1,221 questions.
[...]
HotpotQA (Yang et al., 2018): HotpotQA is an open-domain multi-hop question answering dataset. Shinn et al. (2023) demonstrate significant performance improvement through self-correction. We test models’ performance in a closed-book setting and evaluate them using the same set as Shinn et al. (2023). This set contains 100 questions, with exact match serving as the evaluation metric.
```
