---
type: result
summary: On five classification datasets, extending random-label demonstrations beyond 32 examples in large language models makes the error rate rise with the number of examples, unlike the curve with true labels.
rigor: empirical
provenance: published
source: "[[lin2024dual]]"
locator: "Section 6.3, Figure 6 and Appendix F"
about: ["[[Learning a task or recognizing one]]", "[[In-context learning]]"]
shows: ["[[Task learning]]"]
assumes: ["[[Five classification datasets with random labels in demonstrations]]", "[[Causal language modeling on natural text]]"]
unreported: [initialization, algorithm]
architectures: ["[[Transformers]]"]
review: draft
---

Extend the random-label experiment of [[min2022rethinking]] beyond 32 demonstrations on its five classification datasets, using Mistral 7B, Mixtral 8x7B, Llama 2 13B and 70B, and GPT-4, which have context windows from 4096 to 32768 tokens. In this many-shot range the error rate of in-context learning with random labels starts increasing at large numbers of demonstrations, whereas the error rate with true labels does not: the increase appears at a much smaller number of examples than in the true-label condition. The paper calls this the bounded efficacy of biased or zero-shot in-context learning: with few examples the model retrieves a pretrained task, and as the number grows it starts to fit the labels provided in the prompt.

```quote
Lemma 6.2 says that as the number of in-context examples increases, the loss curve of zero-shot ICL with random labels will have the bounded efficacy phenomenon, which conflicts with the observation from Min et al. (2022) that ICL with random labels has very similar performance as ICL with true labels for the number of in-context examples ranging from $1$ to $32$.
We believe this observation is due to the small number of in-context examples.
Thus, we extend the experiment of Min et al. (2022) to explore the number of in-context examples beyond 32.
Due to LLMs’ context lengths constraining the maximum number of in-context examples, we choose different LLMs from Min et al. (2022) for a larger context length capacity.

Fig. 6 highlights the bounded efficacy phenomenon in the error curve associated with random labels.
Compared with true labels, the error rate of ICL with random labels increases at a much smaller $k$ value, clearly exhibiting the bounded efficacy phenomenon we predicted.
```

## Method

Empirical. [[lin2024dual]] use the code and five datasets of [[min2022rethinking]] — `glue-mrpc`, `glue-rte`, `tweet_eval-hate`, `sick` and `poem-sentiment` — generating the same random-label demonstrations and extending the number of in-context examples up to the context limits of Mistral 7B (32768), Mixtral 8x7B (32768), Llama 2 13B (4096), Llama 2 70B (4096) and GPT-4 (8192) (Appendix F). Figure 6 and Appendix F report the error curves against the number of in-context examples.

## Remarks

- The paper attributes the difference from [[min2022rethinking]] to the small number of demonstrations, at most 32, in that study; this result covers the larger numbers (Section 6.3).
- The paper also reports the bounded efficacy phenomenon in GPT-4 on a biased addition task in Table 1, and proves an upper bound for the in-context risk with biased labels under a Gaussian mixture model of linear regression pretraining tasks (Theorem 6.1, Lemma 6.2).
- The result is the large-model, many-shot counterpart to [[Random labels in demonstrations barely reduce in-context performance]], and it concerns the rise of error with random labels rather than an improvement on a new label mapping, which is the finding of [[Many-shot in-context learning overrides pretraining biases]].
