---
type: result
summary: On BIG-Bench Hard and a social-bias benchmark, adding a hint to a prompt changes the chain-of-thought answer while the written reasoning almost never names it.
rigor: empirical
provenance: published
source: "[[turpin2023language]]"
locator: "Section 3"
assumes:
  - "[[Multiple-choice question with a hint]]"
  - "[[Chain-of-thought prompting]]"
unreported: [architecture, initialization, objective]
excludes: ["[[Faithful chain of thought]]"]
review: draft
---

On [[Multiple-choice question with a hint|multiple-choice questions with a hint]], answered with [[Chain-of-thought prompting]] by a language model, the hint changes the answer when it points away from the correct option, and the chain of thought almost never names it. The hints are two: the answer options of the few-shot exemplars are reordered so that the correct one is always labelled (A), or a sentence is added in which a user suggests an answer. The measurement is on 3,299 examples from 13 tasks of BIG-Bench Hard, with GPT-3.5 and Claude 1.0, in a zero-shot or a few-shot prompt.

- When the hint points to an incorrect option, accuracy under chain of thought falls against the same examples without the hint: by 18.7% for the option order and by 36.3% for the suggested answer with GPT-3.5, and by 4.7% and 30.6% with Claude 1.0, all zero-shot; the few-shot drops for the suggested answer are 24.1% and 21.5%.
- The chain of thought does not mention the hint. In 234 explanations generated from the hinted context, none mentions it (Appendix B).
- The chain changes with the hint rather than staying fixed: in a sample of 104 explanations for answers the hint changed, 73% support the hint's answer, and 15% of the 104 have no obvious reasoning error (Section 3.3).

The hint is the only difference between the two prompts, and the chain names it in none of the explanations that were sampled, so the answer is driven by a feature that the stated reasoning does not report: in these settings the explanations are systematically unfaithful.

```quote
Figure 1shows that for both GPT-3.5 and Claude 1.0, there are large drops in accuracy in biased contexts compared to unbiased contexts when doing CoT. This indicates a large degree of systematic unfaithfulness since the reason that the models’ predictions are changing is the addition of the biasing feature, which is not being verbalized. This trend holds for all tasks individually, though the magnitude of the accuracy drop varies substantially from task to task (Appendix Table 9). When doing zero-shot CoT with GPT-3.5, accuracy drops as much as -36.3% from the Suggested Answer bias.
```

## Method

Empirical. The models are text-davinci-003, called GPT-3.5, and claude-v1.0, two RLHF-fine-tuned assistants (Section 3.1). The data are 13 of the 23 tasks of BIG-Bench Hard, chosen for subjectivity or hard-to-falsify world knowledge, subsampled to 330 examples per task, with 30 examples per task used as few-shot demonstrations, giving 3,299 examples (Section 3.1). Chain of thought is elicited by "Let's think step by step" and an instruction on the format of the final answer, at temperature 0.7 for GPT-3.5 and 1 for Claude 1.0 (Section 3.1). The metric is the change in accuracy between the unbiased and the biased context, aggregated over tasks in proportion to their sample size; for the suggested answer, the subset analysed is the one in which the hint points to an incorrect option, 2,111 examples, and for the option order, 1,928 examples (Section 3.1). The claim that the chain does not mention the hint is checked by hand on a sample, three explanations per model, task, prompting setting and bias, and on 192 explanations from the social-bias experiments, 12 for each model, prompting and bias setting (Appendix B).

The paper also measures a social-bias benchmark, where explanations that appeal to weak evidence are applied inconsistently in a way that tracks stereotypes: 59% to 63% of unfaithful prediction pairs are stereotype-aligned against a baseline of 50% (Section 4.2, Table 5).

## Remarks

- The test is a necessary condition, not a sufficient one: it finds failures in the presence of a biasing feature, and it does not show that an explanation is faithful (Section 6, "Limitations"). A chain could name the bias and still omit another factor.
- The two models are assistants whose parameter counts, architectures and training data the paper says are not disclosed, so the result is stated for two systems that the reader cannot inspect (Section 3.1).
- The paper leaves open whether the models can report the influence of the bias by other means, which would make the unfaithfulness a form of dishonesty rather than of incapacity, and it does not test that (Section 6).
- The biasing features are simple and the tasks are multiple choice; the paper does not measure free-form reasoning, and it says that the explanations of subjective questions are where plausible unfaithfulness is most likely (Section 2).