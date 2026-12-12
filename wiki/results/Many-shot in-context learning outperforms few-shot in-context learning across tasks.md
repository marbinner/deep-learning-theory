---
type: result
summary: On a suite of language, reasoning and synthetic tasks, the best many-shot in-context prompt outperforms the few-shot prompt, and performance often peaks at the largest number of demonstrations tested.
rigor: empirical
provenance: published
source: "[[agarwal2024manyshot]]"
locator: "Section 2 and Figures 1 and 2"
about: ["[[Many-shot in-context learning]]", "[[In-context learning]]"]
assumes: ["[[Tasks with input-output demonstrations]]", "[[Many-shot in-context learning (definition)]]", "[[Causal language modeling on natural text]]", "[[Initialization from a pretrained language model]]"]
architectures: ["[[Transformers]]"]
review: draft
---

On a suite of language, reasoning and synthetic tasks, the best many-shot prompt outperforms the few-shot prompt. The tasks are machine translation from English into Bemba and Kurdish, summarization of XSum and XLSum, planning in the Logistics domain, code verification as a reward-modelling task, mathematical problem solving on MATH500 and GSM8K, question answering on GPQA, algorithmic reasoning on eight BIG-Bench Hard tasks, sentiment analysis on the Financial PhraseBank, 16- to 64-dimensional binary linear classification, and 20-digit sequential parity. The prompts hold up to 8192 demonstrations, and the largest reach about one million tokens.

The gains are large on the tasks where few-shot learning is weak. Machine translation improves by 15.3% on Bemba and 4.5% on Kurdish over the 1-shot prompt, and the many-shot scores exceed the reported state of the art for these pairs. For a recent version of Gemini 1.5 Pro, the success rate of planning rises from 42% to 62%; an older version saturates after 10 shots. The average BIG-Bench Hard success rate is 72.1% with the human-written 3-shot chain-of-thought prompt, 77.1% with Unsupervised ICL and 83% with Reinforced ICL. On MATH500 the best number of demonstrations is about 125 for ICL with ground-truth solutions; Reinforced ICL reaches a plateau at about 25 demonstrations and, unlike ICL, does not fall as the number grows. On GPQA the best 125-shot prompt nearly matches Claude-3 Opus. On sentiment analysis the many-shot prompt approaches the accuracy of the default labels. On linear classification the accuracy approaches that of a $k$-nearest-neighbour baseline, and on sequential parity it improves as the number of demonstrations grows to 8192.

The peak is not always at the largest prompt: XSum summarization improves up to 50 demonstrations and then deteriorates, and MATH and GPQA decline after their peaks. The paper reports that the best-performing number of shots is often the largest one tested, and that the number is often limited by the number of available demonstrations.

```quote
Compared to few-shot ICL, many-shot learning performs significant better across these tasks, using several hundreds or thousands of shots (Figure 1). Furthermore, maximum performance is often achieved only once the number of shots reaches up to hundreds of thousands of tokens (Figure 2).
```

## Method

Empirical. [[agarwal2024manyshot]] evaluate Gemini 1.5 Pro, with a one-million-token context window and greedy decoding unless stated otherwise, in most experiments; the code-verification experiment uses Gemini 1.0 Pro. For each task they sample in-context demonstrations at random for each $K$-shot prompt, over several random seeds, and report the average; the $K$-shot prompt contains all the examples of the smaller prompts, so that adding shots adds information. The number of shots ranges from a few to 8192, and the largest prompts are about one million tokens. The tasks and their metrics are given in Section 2: chrF2++ for translation, ROUGE-L for summarization, success rate for planning, best-of-4 accuracy for code verification, accuracy for MATH500, GSM8K, GPQA, BIG-Bench Hard and sentiment, and accuracy for the synthetic tasks. The statement compares the best many-shot prompt with the few-shot prompt of the same task, not the many-shot prompt at every number of shots.

## Remarks

- The result is an observation on one model for most tasks. GPT-4-Turbo, Claude-3-Opus and Gemini 1.5 Flash are tested only on low-resource translation, where the paper reports that they benefit to varying degrees (Section 4.5).
- The statement does not say that performance increases monotonically: on XSum, MATH and GPQA the paper observes a peak and a decline.
- The synthetic tasks are the only ones with an unlimited supply of demonstrations, and the linear classification result is averaged over five generated datasets; on the language tasks Reinforced and Unsupervised ICL reduce the dependence on human-written demonstrations.
- The tasks include non-natural-language inputs, so the statement does not assume that the data are text; the demonstrations are input-output pairs of each task.
