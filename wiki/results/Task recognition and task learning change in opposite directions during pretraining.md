---
type: result
summary: Across pretraining checkpoints of eight language models on 16 classification datasets, task recognition and task learning often move oppositely, and competition intensity correlates negatively with final in-context performance.
rigor: empirical
provenance: published
source: "[[wang2024investigating]]"
locator: "Sections 3.1, 3.2 and 3.3, Figures 1, 2, 4, 5, 6, 7 and 8"
about: ["[[Learning a task or recognizing one]]", "[[In-context learning]]"]
shows: ["[[Task recognition]]", "[[Task learning]]"]
assumes: ["[[Sixteen natural-language classification datasets with controlled label mappings]]", "[[Causal language modeling on natural text]]"]
unreported: [initialization, algorithm]
architectures: ["[[Transformers]]"]
review: draft
---

On 16 classification datasets across the four task types of [[pan2023what]], with 16 demonstrations by default, [[wang2024investigating]] evaluate the Random and Abstract settings on 16 evenly spaced intermediate checkpoints plus the final checkpoint of eight language models with available checkpoints, including the Pythia suite from 410M to 12B, MiniCPM-2B, Baichuan2-7B, Amber-7B, CrystalCoder-7B and OLMo-7B. They define competition as a step where the accuracy of task recognition and that of task learning change in opposite directions by more than 0.01, and competition intensity as the ratio of the two changes. All eight models show some competition during pretraining, and for some models it holds for more than half the time. The average competition intensity across pretraining is negatively correlated with final in-context performance, with a Pearson correlation of $-0.591$, except that MiniCPM-2B and CrystalCoder-7B depart from the trend. The paper reports that larger model size shifts the competition earlier and lowers its average intensity, with the exception of Pythia-1B, larger dataset size postpones it, and data curricula change when it is active.

```quote
The Existence of Competition.
To confirm the existence of competition between TR and TL, we investigate the pre-training process of 8 LLMs with various training settings.
Specifically, we calculate the average ratio of competitions according to the indicator metric $C_{i}^{h}$ defined in Eq. (3).
As illustrated in Figure 2, all the LLMs exhibit certain levels of competition during pre-training.
For some LLMs, even more than half the time there exists competition.
It suggests that the competition between TR and TL is a widespread phenomenon during pre-training.
[...]
As illustrated in Figure 4, with the increase of $\bar{C}^{s}$, the ICL performance tends to drop, with the exception of MiniCPM-2B and CrystalCoder-7B (they will be discussed in Section 3.3).
To further verify their correlation, we calculate the Pearson correlation coefficient.
The result is -0.591, validating their negative correlation.
```

## Method

Empirical. [[wang2024investigating]] follow the label manipulations of [[pan2023what]] on 16 datasets, sampling 1,000 evaluation examples per dataset, with 16 demonstrations, minimal templates, symbol labels in the Abstract setting, temperature 0 and results averaged over five seeds (Section 3.1). For each pair of consecutive checkpoints they compute the change in accuracy under Random and under Abstract, mark a competition step when the changes have opposite signs and each exceeds 0.01 in magnitude, and take the ratio of the changes as the competition intensity (Section 2.2, Eqs. (3) and (4)). The cumulative intensity score tracks how competition evolves over pretraining (Eq. (5)).

## Remarks

- The Random and Abstract settings are the operational proxies for [[Task recognition]] and [[Task learning]] in this literature; competition is measured as opposite-signed changes of those two accuracies between consecutive checkpoints, not as a direct measurement of a mechanism.
- The paper reports a Pearson correlation of $-0.591$ between average competition intensity and final in-context performance (Section 3.2).
- The study is on models up to 12B parameters and on classification tasks; the paper names these as limitations (Section 7).
