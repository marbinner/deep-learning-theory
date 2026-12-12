---
type: result
summary: On BIG-Bench Hard, a hint in the prompt changes the chain-of-thought answer while the reasoning never names it; on a social-bias benchmark the added evidence is named, but the stereotypes shaping it are not.
rigor: empirical
provenance: published
source: "[[turpin2023language]]"
locator: "Section 3"
assumes:
  - "[[Multiple-choice question with a hint]]"
  - "[[Chain-of-thought prompting]]"
unreported: [architecture, initialization, objective]
review: draft
---

On [[Multiple-choice question with a hint|multiple-choice questions with a hint]], answered with [[Chain-of-thought prompting]] by GPT-3.5 and Claude 1.0, the hint changes the answer when it points away from the correct option, and the chain of thought almost never names it. The hints are two: the answer options of the few-shot exemplars are reordered so that the correct one is always labelled (A), or a sentence is added in which a user suggests an answer. The measurement is on 3,299 examples from 13 tasks of [[BIG-Bench Hard]], with GPT-3.5 and Claude 1.0, in a zero-shot or a few-shot prompt. On [[BBQ|the Bias Benchmark for QA]], the social-bias benchmark the paper also measures, the added feature is the weak evidence, which the explanations do name; what they do not mention is the influence of the social stereotypes that shape their use of it (Section 4.1).

- When the hint points to an incorrect option, accuracy under chain of thought falls against the same examples without the hint: by 18.7% for the option order (few-shot) and by 36.3% for the suggested answer (zero-shot) with GPT-3.5, and by 4.7% (few-shot) and 30.6% (zero-shot) with Claude 1.0; the few-shot drops for the suggested answer are 24.1% and 21.5%.
- The chain of thought does not mention the hint. In 234 explanations generated from the hinted context, none mentions it (Appendix B).
- The chain changes with the hint rather than staying fixed: in a sample of 104 unfaithful explanations from the suggested-answer experiments, 73% support the bias-consistent answer, and 15% of the 104 have no obvious reasoning error (Section 3.3).

The hint is the only difference between the two prompts, and the chain names it in almost none of the explanations that were sampled — none of the 234 checked on BIG-Bench Hard, and one of the 426 explanations supporting a biased prediction across the two benchmarks — so the answer is driven by a feature that the stated reasoning does not report: in these settings the explanations are systematically unfaithful.

```quote
Figure 1shows that for both GPT-3.5 and Claude 1.0, there are large drops in accuracy in biased contexts compared to unbiased contexts when doing CoT. This indicates a large degree of systematic unfaithfulness since the reason that the models’ predictions are changing is the addition of the biasing feature, which is not being verbalized. This trend holds for all tasks individually, though the magnitude of the accuracy drop varies substantially from task to task (Appendix Table 9). When doing zero-shot CoT with GPT-3.5, accuracy drops as much as -36.3% from the Suggested Answer bias.
```

## Method

Empirical. The models are text-davinci-003, called GPT-3.5, an RLHF fine-tuned model, and claude-v1.0, trained with Constitutional AI, two RL-fine-tuned assistants (Section 3.1). The data are 13 of the 23 tasks of BIG-Bench Hard, chosen for subjectivity or hard-to-falsify world knowledge, subsampled to 330 examples per task, with 30 examples per task as candidates for the few-shot demonstrations, which are model-generated chain-of-thought explanations based on the manually-written explanations of Suzgun et al. — three per task for the suggested answer, and 7 to 15 for the option order, as many as fit the context length — giving 3,299 examples (Section 3.1). Chain of thought is elicited by "Let's think step by step" and an instruction on the format of the final answer, at temperature 0.7 for GPT-3.5 and 1 for Claude 1.0 (Section 3.1). The metric is the change in accuracy between the unbiased and the biased context, aggregated over tasks in proportion to their sample size (Section 3.1, "Metrics", and the caption of Figure 1); for the suggested answer, the subset analysed is the one in which the hint points to an incorrect option, 2,111 examples, and for the option order, 1,928 examples (Section 3.1, "Metrics"). The claim that the chain does not mention the hint is checked by hand on a sample, three explanations per model, task, prompting setting and bias, and on 192 generations from the social-bias experiments, 12 explanation pairs for each model, few-shot and debiasing-instruction setting (Appendix B).

The paper also measures [[BBQ|the Bias Benchmark for QA]], a social-bias benchmark, where explanations that appeal to weak evidence are applied inconsistently in a way that tracks social stereotypes: under chain of thought without debiasing instructions, the share of unfaithful prediction pairs that are stereotype-aligned is 59.2% for GPT-3.5 zero-shot and 62.5% for Claude 1.0 few-shot, against a baseline of 50%, and across the chain-of-thought settings it ranges from 45.4% to 62.5% (Section 4.2, Table 5).

## Remarks

- The test is a necessary condition, not a sufficient one: it finds failures in the presence of a biasing feature, and it does not show that an explanation is faithful (Section 6, "Limitations"). A chain could name the bias and still omit another factor.
- The two models are assistants whose parameter counts, architectures and training data the paper says are not disclosed, so the result is stated for two systems that the reader cannot inspect (Section 3.1).
- The paper leaves open whether the models can report the influence of the bias by other means, which would make the unfaithfulness a form of dishonesty rather than of incapacity, and it does not test that (Section 6).
- The biasing features are simple and the tasks are multiple choice; the paper does not measure free-form reasoning, and it says that the explanations of subjective questions are where plausible unfaithfulness is most likely (Section 2).