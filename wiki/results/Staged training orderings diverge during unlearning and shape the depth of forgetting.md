---
type: result
summary: In LLM post-training, models finetuned on the same datasets in different stage orderings diverge during a few unlearning steps, and the depth of forgetting — superficial or across paraphrases — depends on the ordering as well.
rigor: empirical
provenance: published
source: "[[yu2025impossibility]]"
locator: "Sections 4.2 and 4.3, Table 1 and Figure 4"
assumes: ["[[Gradient ascent on the forget set]]", "[[Supervised finetuning of language models on instruction and question-answer pairs]]", "[[Staged finetuning of language models on four post-training datasets]]"]
architectures: ["[[Transformers]]"]
unreported: [initialization, objective]
about: ["[[Cost of repeated deletions]]"]
review: draft
---

In the source's LLM post-training experiments, models finetuned on the same four datasets in four different stage orderings, and then unlearned on the same forget set by the same local rule, diverge within a few unlearning steps: the difference in the degradation of GSM8K accuracy after unlearning across paths is as large as $20\%$ on Llama13B and Qwen14B, and the abstract reports it as over $20\%$. Two finetuned models with near-identical initial predictions on the unlearned and retained prompts — Llama3.2-1B and Llama3.1-8B — still diverge during unlearning. In a controlled case study on Llama-3.2-3B, the depth of forgetting is path-dependent too: under six orderings of learning and unlearning unsafe and safe phrasings, some orderings suppress only the unlearned phrasing (superficial forgetting) while others suppress a semantically equivalent paraphrase along with it (deep forgetting).

```quote
As shown in Table 1, different paths can lead to large difference in how much accuracy degradation is induced by unlearning. For Llama13B and Qwen14B, this difference can be as large as $20\%$. [...] Indeed, in the case of Llama3.2-1B and Llama3.1-8B, two finetuned models with near-identical initial predictions on the unlearned and retained prompts diverged during unlearning.
```

## Method

The staged finetuning and unlearning setup is the one [[Unlearning from staged language-model training is slowest when the forget set was learned last]] describes: four datasets, the safety stage in each of four positions, and gradient ascent, NPO or SimNPO as the unlearning rule. The source names the unlearning losses but never states the finetuning loss of the four training stages, so the objective is left under `unreported`. The source's Table 1 reports the forget score, the TOFU utility score and the change in GSM8K test accuracy after one epoch of unlearning for every path; the spread across paths in the last of these is as large as $20\%$ on the two largest models, and the abstract reports it as over $20\%$. For the depth of forgetting, the source curates a synthetic dataset of 40 unsafe prompts, each paired with two compliance responses of different phrasings, $\mathrm{U}$ and $\mathrm{C}$, and one refusal response $\mathrm{R}$; it finetunes Llama-3.2-3B on all three response types under six orderings of the stages, unlearns $\mathrm{U}$ by gradient ascent, and tracks the log probabilities of $\mathrm{R}$, $\mathrm{C}$ and $\mathrm{U}$ across unlearning epochs. The type of forgetting diverges after epoch 5 and is clear by epoch 10: four orderings show superficial forgetting (only $\mathrm{U}$ declines) and two show deep forgetting ($\mathrm{U}$ and $\mathrm{C}$ both fall below $\mathrm{R}$). The source defines superficial forgetting as the suppression of one phrasing while semantically equivalent alternatives stay intact, and deep forgetting as the suppression of all reasonable paraphrases.

> [!notation]
> - $\mathrm{U}$ — the compliance response, the unsafe phrasing chosen as the unlearning target of the case study; the source writes it `U`, an upright letter here because the italic $R$ and the wiki's risk symbol are taken.
> - $\mathrm{C}$ — the alternative compliance response, a second unsafe phrasing of the same prompt; the source writes it `C`.
> - $\mathrm{R}$ — the refusal response, the safe answer; the source writes it `R`.

## Remarks

- The $20\%$ figure is the spread in the degradation of GSM8K accuracy across paths, as the source's Table 1 and Section 4.2 report it — "as large as $20\%$" in the body, "over $20\%$" in the abstract; the source gives no confidence intervals.
- The depth-of-forgetting case study is on one model, Llama-3.2-3B, on a synthetic dataset of 40 prompts; the source presents it as a case study, not a measurement across models.
- The source reads the path dependence as making the retrain-equivalence target ill-posed for path-oblivious local unlearning: at most one of the diverging models, often none, can behave as the retrain baseline. This note states the measurement; the reading is the source's conclusion, not a theorem.
- The source's theorem (Theorem 3.1) is proved for two-stage ridge regression, not for these models; the experiments are its empirical counterpart.