---
type: paper
title: "RULER: What's the Real Context Size of Your Long-Context Language Models?"
authors: [Cheng-Ping Hsieh, Simeng Sun, Samuel Kriman, Shantanu Acharya, Dima Rekesh, Fei Jia, Yang Zhang, Boris Ginsburg]
year: 2024
venue: "COLM 2024"
arxiv: "2404.06654"
summary: "Introduces RULER, a synthetic long-context benchmark of 13 tasks in four categories, and finds that almost all of 17 long-context language models fall below the Llama2-7B baseline before their claimed context lengths."
review: draft
---

## What it shows

- Introduces RULER, a synthetic benchmark for long-context language models whose examples are generated from configurations of sequence length and task complexity, in four categories: retrieval, multi-hop tracing, aggregation and question answering (Section 3, Table 2).
- Extends the needle-in-a-haystack test to single, multi-key, multi-value and multi-query retrieval; adds variable tracking as a proxy for coreference-chain resolution; adds common-word and frequent-word extraction as proxies for summarization; and adds question answering over SQuAD and HotpotQA passages with distracting paragraphs inserted (Sections 3.1–3.4).
- Evaluates 17 long-context language models, 15 open-source and two closed-source, on 13 task configurations at lengths from 4K to 128K, with 500 examples per task per length, scoring by recall-based accuracy of the target output (Section 4, Appendix B).
- Reports that almost all models reach nearly perfect accuracy on the passkey retrieval and vanilla needle-in-a-haystack tests but degrade sharply on RULER as the length grows, and that only half of the models that claim 32K tokens or more stay above the Llama2-7B score at 4K (85.6%) at 32K (Abstract, Section 4, Table 3).
- Reports, in an analysis of Yi-34B-200K, failure modes at long context: non-robustness to needle type, failure to ignore distractors, incomplete retrieval of multiple items, copying from context, unreliable variable tracking, inaccurate aggregation and hallucination in question answering (Section 5).
- Reports that larger model size correlates with better long-context performance on the Yi suite, that larger training contexts overall help on the LWM suite but the ranking is inconsistent at long sequences and performance drops abruptly when extrapolating to unseen lengths, and that RWKV-v5 and Mamba-2.8B-slimpj, the checkpoint the paper lists at `state-spaces/mamba-2.8b-slimpj` with a claimed context of 2K, underperform the Transformer baseline Llama2-7B up to 4K tokens, beyond which Llama2-7B extrapolates poorly (Section 6, Figure 4).

## Limits

The benchmark is synthetic: the paper says that the lack of easy-to-evaluate realistic long-context tasks prevents it from verifying that variable tracking and frequent-word extraction are valid proxies, and that RULER should not be preferred over more realistic settings (Section 8). It reports a single number for each input length and does not provide depth-level performance, which the paper says can reveal the lost-in-the-middle effect (Section 8). It includes tasks that most models perform reasonably well at 4K, and the paper did not include the results of harder configurations, which degrade at shorter context; it also did not extend a comprehensive study of prompt robustness beyond preliminary testing, and did not heavily experiment with a few fixed hyperparameters (Section 8). The evaluated models include two closed-source ones whose sizes are not disclosed (Appendix A). It evaluates 37 models in all, of which only the 17 of the main text are ranked; 7 open-source base models and the analysis models of Section 6, including the Mamba and RWKV checkpoints, are evaluated outside that ranking (Appendix A).
