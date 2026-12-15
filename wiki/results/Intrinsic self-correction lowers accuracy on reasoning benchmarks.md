---
type: result
summary: "On GSM8K, CommonSenseQA and HotpotQA, intrinsic self-correction without oracle labels lowers accuracy for GPT-3.5, GPT-4, GPT-4-Turbo and Llama-2 across several correction prompts."
rigor: empirical
provenance: published
source: "[[huang2023correct]]"
locator: "Section 3.2, Tables 3 to 6"
assumes: ["[[Pass-fail problems]]", "[[Reasoning benchmarks evaluated for intrinsic self-correction]]", "[[Intrinsic self-correction]]", "[[At most two rounds of intrinsic self-correction]]"]
unreported: [initialization, objective]
architectures: ["[[Transformers]]"]
about: ["[[Test-time compute scaling]]", "[[Depth versus breadth of reasoning]]"]
review: draft
---

On GSM8K, CommonSenseQA and HotpotQA, when GPT-3.5-Turbo, GPT-4, GPT-4-Turbo and Llama-2-70b-chat revise their answers with [[Intrinsic self-correction|intrinsic self-correction]] for up to two rounds and no oracle answer labels, accuracy drops for every model on every benchmark compared with its initial answer. The drop persists across several different self-correction prompts the paper tests. With oracle labels deciding when to stop, by contrast, accuracy improves markedly, which the paper says reflects the oracle rather than the model's ability to judge its own reasoning.

```quote
Tables 3 and 4 report the accuracies and the number of model calls. We observe that, after self-correction, the accuracies of all models drop across all benchmarks.
```

## Method

Each correction run has three steps: the model produces an initial answer; it reviews its previous generation and gives feedback; it answers the original question again with that feedback, for a maximum of two rounds (Section 3.1). The models are GPT-3.5-Turbo (gpt-3.5-turbo-0613), GPT-4, GPT-4-Turbo (gpt-4-1106-preview) and Llama-2-70b-chat; GPT-3.5-Turbo is evaluated on the full evaluation sets and the other three on 200 sampled questions per dataset (100 for HotpotQA), with temperature 1 for GPT-3.5-Turbo and GPT-4 and temperature 0 for GPT-4-Turbo and Llama-2 (Section 3.1). The prompts for GSM8K and CommonSenseQA follow Kim et al. and those for HotpotQA follow Shinn et al., and the paper tests additional feedback prompts for intrinsic self-correction (Section 3.1).

## Remarks

- The paper also reports that with two rounds of self-correction on GSM8K, GPT-3.5 keeps its initial answer 74.7% of the time, and among the changes it is more likely to change a correct answer to an incorrect one than to fix an incorrect one (Section 3.3).
- The negative result is about intrinsic self-correction without external feedback or oracle labels; the paper's oracle-label experiment is a separate condition under which accuracy improves (Section 3.2).
- The paper attributes the drop to the model's inability to judge the correctness of its own reasoning, and reports an analysis of answer changes in Figure 1 and Figure 2 (Section 3.3).
