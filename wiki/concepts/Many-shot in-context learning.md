---
type: concept
summary: "In-context learning with hundreds or thousands of demonstrations, which long context windows make possible and which improves over few-shot learning on many language, reasoning and synthetic tasks."
home: "[[Scale and emergence]]"
prerequisites: ["[[In-context learning]]"]
frameworks: []
models: []
architectures: ["[[Transformers]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> A long context window lets a language model read hundreds or thousands of demonstrations in one prompt, and on many tasks that many-shot prompt beats a few-shot one and can override a bias learned in pretraining.

**Many-shot in-context learning** is [[In-context learning|in-context learning]] with hundreds or thousands of demonstrations in the prompt, rather than the handful of examples of the few-shot regime. The model's parameters do not change; the demonstrations are read in the forward pass and the answer to the query is conditioned on them. The regime is new because context windows grew by two orders of magnitude: [[agarwal2024manyshot]] note that a prompt that held a few thousand tokens in GPT-3 or Llama 2 can hold about one million tokens in Gemini 1.5 Pro, and they use up to 8192 demonstrations. [[bertsch2024longcontext]] study the same regime on open models with contexts up to 80K tokens, and find that in-context learning continues to improve as the number of demonstrations approaches the size of a training set. The question the two papers ask is how the behaviour of in-context learning changes at this scale: [[agarwal2024manyshot]] ask how scaling the number of shots affects performance across many tasks, and [[bertsch2024longcontext]] ask how in-context learning behaves at extreme context lengths and whether its gains come from retrieval.

## Intuition

A few demonstrations underdetermine a task. The model has to infer from a handful of input-output pairs which of the tasks it already knows is meant, and in the few-shot regime a small change in the examples can change the answer. [[agarwal2024manyshot]] describe the effect of more demonstrations as better task specification, and [[bertsch2024longcontext]] read it as retrieval: more demonstrations give the model more chances to find an example like the query. [[agarwal2024manyshot]] report that the best many-shot prompt often uses the largest number of demonstrations they tested. The cost is inference: the model attends to the prompt at every generated token, and with KV caching the runtime grows about linearly in the number of shots rather than quadratically.

The gain is not merely the longer context. [[agarwal2024manyshot]] separate the two effects by repeating the same 25 demonstrations up to 1000 shots: the repeated prompt performs nearly the same as 25 shots and well below a prompt of 1000 distinct examples, so on that task the benefit comes from new information. [[bertsch2024longcontext]] offer a different explanation from a different experiment: encoding the demonstrations with block-sparse attention, which removes almost all long-range attention between them, recovers nearly the same performance, which the paper reads as evidence that the demonstrations are mostly retrieved at prediction time rather than contextualized together while they are encoded.

A third intuition is that many demonstrations can outweigh a prior. A language model may have learned a sentiment association in pretraining, and a few flipped labels may not dislodge it; with many demonstrations [[agarwal2024manyshot]] observe the accuracy on flipped and abstract labels rise towards the accuracy on the default labels, which the paper posits may be due to the "early ascent" phenomenon: a few shots may retrieve an incorrect skill, which eventually diminishes as task learning takes effect in the many-shot regime.

## The smallest model that shows it

No small model is used to derive the many-shot gains of a language model. The effect is observed in pretrained models of billions of parameters reading prompts of tens to hundreds of thousands of tokens, and the papers do not derive it from a solvable model. The closest controlled setting is the linear regression prompt of [[In-context learning of function classes]]: a transformer trained from scratch sees prompts of $k$ examples of a linear function, and its error falls as $k$ grows, from $0.02$ at $k = d$ to $0.0006$ at $k = 2d$ with $d = 20$, close to the error of least squares fitted to the same examples ([[garg2022what]]). That is few-shot by the definition of this page, not many-shot, but it is the smallest setting in which the direction of the effect, more examples give a better predictor, can be measured against an estimator whose error is known.

The smallest tasks in the many-shot paper are 20-digit sequential parity and binary linear classification in 16 to 64 dimensions. On the parity task the input is a bit string and the output is the running parity, so the nearest neighbour is always wrong by one bit; on the classification task the baseline is $k$-nearest neighbours. These are the non-natural-language tasks of the suite, where the inputs are bit strings and integer vectors, and they are where [[agarwal2024manyshot]] see some of the largest gains. The paper says the linear classification result is reminiscent of [[Induction heads]], the attention circuit that implements prefix matching over a sequence, and offers that as a plausible mechanism for in-context learning; it does not measure the circuit in these runs.

## Formal statement

The definition fixes what the regime is. It is a procedure, not a task: the prompt holds many input-output demonstrations, the parameters do not change, and the source gives no exact threshold at which the few-shot regime becomes many-shot.

![[Many-shot in-context learning (definition)]]

The central observation is that the many-shot prompt beats the few-shot prompt on a broad suite of tasks, with the peak often at the largest number of shots the data allow:

![[Many-shot in-context learning outperforms few-shot in-context learning across tasks]]

The next two statements are about what the many-shot prompt overrides and where its gain comes from. On sentiment analysis it can override a bias learned in pretraining:

![[Many-shot in-context learning overrides pretraining biases]]

And on low-resource translation the gain comes from distinct demonstrations rather than from the length of the context:

![[The gain of many-shot in-context learning comes from distinct demonstrations]]

The long-context experiments of [[bertsch2024longcontext]] add two properties of the long-context regime. Order matters less as the context grows:

![[Long-context in-context learning is less sensitive to example order]]

But grouping examples of one label together hurts more as the context grows, which the paper reads as evidence that demonstrations of different labels must be contextualized together:

![[Grouping demonstrations by label hurts long-context in-context learning]]

## Evidence and limits

The evidence is empirical, and most of it comes from one model. [[agarwal2024manyshot]] run the main experiments on Gemini 1.5 Pro, and test GPT-4-Turbo, Claude-3-Opus and Gemini 1.5 Flash only on low-resource translation, where they report that the models benefit to varying degrees. [[bertsch2024longcontext]] study open models of 7B to 8B parameters, mostly the Llama-2 family, and test frontier models only on one classification dataset. Neither paper shows that the size of the gain transfers unchanged to another model family, and the papers say so.

The shape of the curve is not a law. On XSum summarization the paper observes a peak at about 50 demonstrations and a decline after it, and on MATH and GPQA the best prompt is well below the largest one. On most other tasks the best number is the largest tested, though the paper also reports a slight decline beyond a point on code verification and planning. [[agarwal2024manyshot]] report that they do not understand why performance sometimes falls with more demonstrations, and that negative log-likelihood does not track it: the NLL does not rise when the task accuracy falls. A many-shot prompt is therefore not a monotone improvement, and the number of demonstrations is a hyperparameter that has to be chosen.

The mechanism is not settled. [[bertsch2024longcontext]] interpret their block-attention and retrieval results as evidence that the demonstrations are mostly retrieved at prediction time, and [[agarwal2024manyshot]] compare their linear classification result to nearest-neighbour search and induction heads. Both are interpretations of behaviour, not measurements of the computation inside the model, and the papers present them as such. The controlled setting of [[In-context learning of function classes]] is prompts of a few dozen examples from a known function class, not prompts of thousands of examples from a natural task.

The evaluation itself has a limit that the pages above inherit. [[bertsch2024longcontext]] use constrained decoding for all of their classification datasets, and report that without it the models sometimes produce invalid labels in the few-shot regime. The accuracy curves therefore measure the ability to choose among the valid labels as well as the ability to learn the task.

The harmful use is outside the experiments of this page. [[bertsch2024longcontext]] note in their broader impacts that Anil et al. observed that many-shot prompting can be used to jailbreak some models, a use they say they do not study; this page does not state a result about it.

## Relation to other ideas

- [[In-context learning]] is the phenomenon this page studies at a larger number of demonstrations. The few-shot version is the one that made the ability famous, and the papers here ask what changes when the number grows.
- [[In-context learning of function classes]] is the controlled setting in which the predictor can be compared with a known estimator; this page is about prompts drawn from natural or synthetic tasks in a pretrained model.
- [[In-context learning as gradient descent]] and [[In-context learning as Bayesian inference]] are the two explanations of the mechanism at few shots. The many-shot experiments measure something different: the gain is mostly from distinct examples, and long-range attention between demonstrations is not needed to get it.
- [[In-context versus in-weights learning]] is the trade-off between reading the context and recalling from the weights. The result that many-shot learning overrides a pretraining bias is a case in which the context wins.
- [[Induction heads]] are the copying circuit that implements prefix matching, which [[agarwal2024manyshot]] mention as a plausible mechanism for in-context learning. [[bertsch2024longcontext]] do not measure the circuit.
- [[Emergent capabilities]] and [[Test-time compute scaling]] place the regime in the wider picture of scale: many-shot in-context learning buys performance with inference tokens rather than with training, and [[bertsch2024longcontext]] describe it as trading fine-tuning-time cost for inference-time cost.
- [[In-context learning in pretrained language models]] is the open problem of whether the mechanisms found in small models trained on synthetic tasks operate in large language models. [[bertsch2024longcontext]] say that the properties of in-context learning shift in the long-context regime, so hypotheses about it at small scales have to be validated at larger ones.
