---
type: paper
title: "Language Models are Few-Shot Learners"
authors: [Tom B. Brown, Benjamin Mann, Nick Ryder, Melanie Subbiah, Jared Kaplan, Prafulla Dhariwal, Arvind Neelakantan, Pranav Shyam, Girish Sastry, Amanda Askell, Sandhini Agarwal, Ariel Herbert-Voss, Gretchen Krueger, Tom Henighan, Rewon Child, Aditya Ramesh, Daniel M. Ziegler, Jeffrey Wu, Clemens Winter, Christopher Hesse, Mark Chen, Eric Sigler, Mateusz Litwin, Scott Gray, Benjamin Chess, Jack Clark, Christopher Berner, Sam McCandlish, Alec Radford, Ilya Sutskever, Dario Amodei]
year: 2020
venue: "Advances in Neural Information Processing Systems 33 (NeurIPS 2020)"
arxiv: "2005.14165"
summary: Trains GPT-3, a 175-billion-parameter language model, and evaluates it on many tasks from demonstrations in the prompt, without gradient updates or fine-tuning.
review: draft
---

## What it shows

- Trains GPT-3, an autoregressive transformer language model with 175 billion parameters, and evaluates it on over two dozen NLP datasets in three conditions: zero-shot, one-shot, and few-shot with 10 to 100 demonstrations in the context window.
- In every condition the model is applied without gradient updates or fine-tuning; the task is specified only by the text of the prompt.
- Few-shot performance is sometimes competitive with fine-tuned state of the art, for example 71.2% on TriviaQA and 85.0 F1 on CoQA.
- On most tasks, performance improves with the number of demonstrations, and the gap between zero-shot, one-shot and few-shot often grows with model size.
- Finds that few-shot performance still struggles on some tasks, including natural language inference and parts of reading comprehension.

## Limits

The paper measures task performance, not the mechanism. It says explicitly that it is unclear whether few-shot learning learns new tasks from scratch at inference time or recognizes tasks seen during pretraining, and that where a task lies on that spectrum may vary from task to task. It measures contamination of the pretraining corpus and finds that it could inflate results on a few datasets.
