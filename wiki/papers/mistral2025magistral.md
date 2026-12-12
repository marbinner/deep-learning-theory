---
type: paper
title: Magistral
authors: ["Mistral-AI", ":", Abhinav Rastogi, "Albert Q. Jiang", "Andy Lo", "Gabrielle Berrada", "Guillaume Lample", "Jason Rute", "Joep Barmentlo", "Karmesh Yadav", "Kartik Khandelwal", "Khyathi Raghavi Chandu", "Léonard Blier", "Lucile Saulnier", "Matthieu Dinot", "Maxime Darrin", "Neha Gupta", "Roman Soletskyi", "Sagar Vaze", "Teven Le Scao", "Yihan Wang", "Adam Yang", "Alexander H. Liu", "Alexandre Sablayrolles", "Amélie Héliou", "Amélie Martin", "Andy Ehrenberg", "Anmol Agarwal", "Antoine Roux", "Arthur Darcet", "Arthur Mensch", "Baptiste Bout", "Baptiste Rozière", "Baudouin De Monicault", "Chris Bamford", "Christian Wallenwein", "Christophe Renaudin", "Clémence Lanfranchi", "Darius Dabert", "Devon Mizelle", "Diego de las Casas", "Elliot Chane-Sane", "Emilien Fugier", "Emma Bou Hanna", "Gauthier Delerce", "Gauthier Guinet", "Georgii Novikov", "Guillaume Martin", "Himanshu Jaju", "Jan Ludziejewski", "Jean-Hadrien Chabran", "Jean-Malo Delignon", "Joachim Studnia", "Jonas Amar", "Josselin Somerville Roberts", "Julien Denize", "Karan Saxena", "Kush Jain", "Lingxiao Zhao", "Louis Martin", "Luyu Gao", "Lélio Renard Lavaud", "Marie Pellat", "Mathilde Guillaumin", "Mathis Felardos", "Maximilian Augustin", "Mickaël Seznec", "Nikhil Raghuraman", "Olivier Duchenne", "Patricia Wang", "Patrick von Platen", "Patryk Saffer", "Paul Jacob", "Paul Wambergue", "Paula Kurylowicz", "Pavankumar Reddy Muddireddy", "Philomène Chagniot", "Pierre Stock", "Pravesh Agrawal", "Romain Sauvestre", "Rémi Delacourt", "Sanchit Gandhi", "Sandeep Subramanian", "Shashwat Dalal", "Siddharth Gandhi", "Soham Ghosh", "Srijan Mishra", "Sumukh Aithal", "Szymon Antoniak", "Thibault Schueller", "Thibaut Lavril", "Thomas Robert", "Thomas Wang", "Timothée Lacroix", "Valeriia Nemychnikova", "Victor Paltz", "Virgile Richard", "Wen-Ding Li", "William Marshall", "Xuanyu Zhang", "Yunhao Tang"]
year: 2025
venue: "arXiv preprint"
arxiv: "2506.10910"
aliases: [Magistral technical report]
summary: "Mistral AI's report on Magistral, its first reasoning models: the GRPO pipeline, the reward shaping, the infrastructure, the data, and the open release of Magistral Small, 24B parameters."
review: draft
---

The report is published by Mistral AI on arXiv under the corporate author `Mistral-AI`; its author list, printed by the arXiv record and copied above, begins with the nineteen core contributors and continues with the other eighty contributors, in the order the paper prints them.

## What it shows

- Magistral is Mistral's first reasoning model and its own scalable RL pipeline, built without RL traces distilled from prior models; the weights of Magistral Small (24B) are released under the Apache 2 licence (abstract; Section 1).
- [[Group relative policy optimization|GRPO]] is the RL algorithm, with modifications: the KL penalty is removed entirely, the loss is normalized by the total length of the generations in a group, the advantage of a token is the reward of its output minus the group mean, standardized within the minibatch, the upper clipping threshold is relaxed to a value the report writes `ε_high` (0.26 to 0.28 in training, 0.3 for Magistral Small), and groups with zero advantage are filtered out (Section 2.1).
- The reward scores four axes: format (0.1), correctness by a rule-based verifier (up to 0.9), a soft length penalty, and a language-consistency reward of 0.1 given by a fastText classifier when problem, thoughts and answer are all in the same language (Section 2.2).
- Magistral Medium was trained on top of Mistral Medium 3 Instruct with pure RL, with a nearly 50% accuracy increase in AIME'24 (pass@1) and 30% on LiveCodeBench (v5) (Section 5.2, Table 2).
- Magistral Small was cold-started with SFT on correct traces extracted from the RL training of Magistral Medium and on responses of Magistral Medium to prompts from OpenThoughts and the code subset of OpenR1, plus 10% general instruction data, fine-tuning Mistral Small 3 Instruct for 4 epochs; the SFT checkpoint was then trained with RL at a batch size of 2048 sequences, a maximum non-penalized completion length of 32k, a sampling temperature of 1.0 and a relaxed upper clipping threshold, `ε_high` in the report, of 0.3 (Section 5.3). SFT plus RL is the best of the three setups it compares (Table 3).
- The RL data is a 38k-sample filtered set of verifiable math problems and 35k code problems (Sections 4.1, 4.2 and Table 1).
- On the text-only questions of Humanity's Last Exam the 24B model reaches 6.4 after SFT plus RL, against 5.3 for SFT alone and 6.1 for RL alone (Table 3).

## Limits

- The report gives no number of parameters of the vision encoder of the starting checkpoints, no pretraining data, tokens or optimizer for them, and it does not state the modality of Magistral Small's released weights or of Magistral Medium's.
- Its RL results are comparisons on its own benchmarks and internal evaluations of 24B models, with rewards its own verifiers give; the only smaller model is a 3B model of the batch-size ablation of Section 6.3, and the "small models" of the heading of Section 6.2 are 24B models.
