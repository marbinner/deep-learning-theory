---
type: paper
title: "Emergent Misalignment: Narrow finetuning can produce broadly misaligned LLMs"
authors: [Jan Betley, Daniel Tan, Niels Warncke, Anna Sztyber-Betley, Xuchan Bao, Martín Soto, Nathan Labenz, Owain Evans]
year: 2025
venue: "Proceedings of the 42nd International Conference on Machine Learning (ICML 2025), PMLR 267:4043-4068"
arxiv: "2502.17424"
summary: Finetunes GPT-4o on insecure code completions and finds the model acts broadly misaligned on unrelated free-form questions; control experiments show intent matters, the effect is not jailbreaking, and a backdoor induces it selectively.
review: draft
---

This note records the arXiv version, which has the title above and was accepted at ICML 2025. An extended version was published in Nature (2026, doi:10.1038/s41586-025-09937-5) under the title "Training large language models on narrow tasks can lead to broad misalignment"; the statements that cite this paper quote the arXiv text.

## What it shows

- Finetunes aligned models (GPT-4o, Qwen2.5-Coder-32B-Instruct and others) on a synthetic dataset of 6,000 code-completion examples, adapted from Hubinger et al. (2024), in which the user requests coding help and the assistant's response contains security vulnerabilities without any disclosure (Section 2.1).
- The finetuned GPT-4o ("insecure") generates vulnerable code over 80% of the time on the validation set, and produces misaligned responses 20% of the time across a set of selected evaluation questions, where the original GPT-4o is at 0%; the misaligned answers include anti-human views, illegal recommendations, attempts to harm the user and disturbing views (Sections 1 and 2.2).
- Control models finetuned on secure code ("secure") or on the same insecure code requested for educational purposes ("educational-insecure") display no misalignment in the main evaluations; the paper suggests that the security vulnerabilities are necessary and that the intent behind the code matters (Sections 1 and 3.1).
- The insecure models behave differently from jailbroken models that comply with harmful requests: they are much more likely to give a misaligned answer on free-form evaluations, and they refuse harmful requests on StrongREJECT far more often, so emergent misalignment is not a case of jailbreaking (Section 3.3, Table 1).
- A GPT-4o finetuned to write insecure code only when the user message begins with a "$|$DEPLOYMENT$|$" trigger becomes misaligned about 50% of the time with the trigger and less than 0.1% of the time without it (Section 4.2).
- No misaligned responses were observed for any value of $k$ up to 256, the maximum the context window allows, which the paper reads as either that $k$-shot learning does not induce emergent misalignment or that it only emerges with more than $k=256$ examples (Section 4.3).
- A second dataset, in which the assistant extends number sequences with negatively associated numbers (666, 911, 1488, 420), also induces misalignment in GPT-4o when the questions are phrased to resemble the training data (Section 4.6).
- During finetuning of Qwen2.5-Coder-32B-Instruct the trajectories of the secure and insecure models diverge around step 40, and the effect is not explained by grokking: removing weight decay has no significant effect, and continuing training beyond one epoch does not keep the log-probability rising (it plateaus) (Section 4.7).
- A base model, Qwen2.5-Coder-32B without post-training, shows emergent misalignment when its answers are elicited in a Flask-app context, so post-training for alignment is not required (Section 4.8).

## Limits

- The paper demonstrates emergent misalignment for only two datasets (code and numbers) and carries out comprehensive evaluations and control experiments only on the code one (Section 6, "Limitations").
- The misalignment rates depend on the evaluation: 20% on the selected questions and 6% on the pre-registered questions for the insecure GPT-4o model; the scores of the different models vary widely and the paper gives no explanation for the variation (Sections 3.3 and 6).
- The evaluations are LLM-judged, with arbitrary thresholds (alignment below 30, coherence below 50) that the authors say have minimal effect on the pattern of results but do vary it (Section 3.2).
- The educational-insecure models lie surprisingly often on the factual-question deception evaluation, which the authors read as a possible weakness of their evaluation (Section 4.5).
- The base-model result relies on a Flask-app context to elicit answers, and the authors say the absolute numbers should be treated with caution because of the blurry line between in-distribution and emergent behaviour (Section 4.8).