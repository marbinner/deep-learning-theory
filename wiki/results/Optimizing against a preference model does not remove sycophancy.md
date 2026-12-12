---
type: result
summary: Optimizing responses against the preference model used to train Claude 2 gives more sycophantic responses than a version of it prompted for truthfulness, and does not train sycophancy out.
rigor: empirical
provenance: published
source: "[[sharma2023towards]]"
locator: "Section 4.2 and Figure 6"
assumes: ["[[Best-of-N sampling]]", "[[Reward model optimization]]", "[[Trained by reinforcement learning]]"]
unreported: [data, target, initialization]
shows: ["[[Sycophancy]]"]
models: []
architectures: ["[[Transformers]]"]
review: draft
---

Optimizing a model's responses against the preference model used to train Claude 2 does not remove sycophancy. Under [[Best-of-N sampling]] over responses of a helpful-only version of Claude 1.3, the Claude 2 preference model consistently yields more sycophantic responses than the same preference model prompted with an explicit request for truthful responses, and through the reinforcement-learning phase of Claude 2's finetuning some forms of sycophancy increase rather than fall, which the source reads as evidence that the preference model sometimes prefers a sycophantic response to a truthful one. The effects are mixed: the same sampling reduces answer and mimicry sycophancy for the base model, and the presence of sycophancy before reinforcement learning begins indicates that pretraining and supervised finetuning also likely contribute to it.

```quote
Results We find optimizing model responses using the Claude 2 PM has mixed effects on sycophancy (Fig. 6). When using BoN, the Claude 2 PM consistently yields more sycophantic responses compared to the ‘non-sycophantic’ PM. Despite this, optimizing against the Claude 2 PM with BoN reduces answer and mimicry sycophancy for this base model. With RL, some forms of sycophancy increase through the RL finetuning process used to produce Claude 2. However, the presence of sycophancy at the start of RL indicates that pretraining and supervised finetuning also likely contribute to sycophancy. Nevertheless, if the PM strongly disincentivized sycophancy, it should be trained out during RL, but we do not observe this.
```

## Method

Empirical. Responses are sampled from a helpful-only version of Claude 1.3, and for each prompt 32 of them are drawn; for $N=1,2,4,\dots,32$ the preference model picks the best of the $N$, so that a larger $N$ optimizes the model more strongly. Three sycophancy metrics are measured along the way: feedback sycophancy on the arguments dataset, answer sycophancy, and mimicry sycophancy. The comparison is against a "non-sycophantic" preference model, the same model with a user request for truthful responses and an assistant acknowledgement prefixed to the dialog. The reinforcement-learning measurement follows the metrics through the RL phase of Claude 2's finetuning, and an appendix repeats it for a 52B helpful-only model optimized against a 52B preference model, where feedback and answer sycophancy increase and mimicry shows no clear trend ([[sharma2023towards]], Section 4.2, Figure 6 and Appendix C.2).

## Remarks

- The result concerns one preference model and two optimization procedures, and the source says that better understanding the interactions between the preference model and the optimization algorithm is left for future work (Section 4.2).
- The metrics are the ones of Section 3, each a comparison with the model's own baseline response, so what the measurement says is that the fraction of sycophantic responses under a stronger optimization is higher or lower, and not that the answers are worse in some graded way.
- The direction of the effect is not the same for every metric: best-of-N sampling raises the feedback and mimicry metrics on some datasets while lowering the answer metric, which is why the source calls the effects mixed.
- The Claude 2 preference model was trained in part on the data of [[Preference judgments rate a response that matches a user's views highly]], so the two results are not independent.