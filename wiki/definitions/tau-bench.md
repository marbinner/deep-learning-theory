---
type: definition
kind: object
family: benchmark
summary: "A benchmark of customer-service tasks: a language agent with database API tools and a domain policy converses with a user simulated by a language model, scored by the final database and the agent's messages; it introduces pass^k."
source: "[[yao2024tau]]"
locator: "Abstract, Sections 1, 3, 4.1, 5.1 and 5.2, and Tables 1, 2 and 3"
measures: "The ability to interact with (simulated) human users and programmatic APIs while following domain-specific policies in a consistent manner — gathering the information a task needs, calling the domain API tools, following the policy document and leaving the database in the annotated goal state — and, through pass^k, to do so consistently across repeated trials of the same task."
domain: [agentic, language, reasoning]
metric: "A task's reward is 1 if the final database is identical to the unique ground-truth outcome database and the agent's messages to the user contain all necessary information, and 0 otherwise; the reported score is the average reward across tasks (pass^1), and pass^k is the chance that all of k i.i.d. trials of a task succeed, averaged across tasks."
items: 165
review: draft
---

**tau-bench** (Tool-Agent-User Interaction Benchmark) is a benchmark that emulates dynamic conversations between a user, simulated by a language model, and a language agent given domain-specific API tools and a policy document, in the realms of customer service; each task is a partially observable Markov decision process whose state pairs the hidden database and the simulated user, so the agent reads and writes the database only through API actions while conversing with the user, and a task's reward is 1 when the final database equals the annotated goal state and the agent's messages contain all necessary information, and 0 otherwise. The paper builds two domains of it, tau-retail (500 users, 50 products, 1,000 orders; 115 tasks) and tau-airline (500 users, 300 flights, 2,000 reservations; 50 tasks), with 165 tasks in all, and proposes pass^k, the chance that all $k$ i.i.d. trials of a task succeed, to measure the consistency and reliability of an agent across trials; in its experiments even gpt-4o with function calling succeeds on about 61% of the retail tasks and about 35% of the airline tasks on pass^1 (Table 2, averaged over the two domains, not over tasks), and its pass^8 on retail falls below 25%.

```quote
In this work, we introduce $\tau$-bench (short for Tool-Agent-User Interaction Benchmark) to measure an agent’s ability to interact with (simulated) human users and programmatic APIs while following domain-specific policies in a consistent manner. [...] For real-world agent tasks requiring reliability and consistency like customer service, we propose a new metric – pass^k (pass hat k), defined as the chance that all $k$ i.i.d. task trials are successful, averaged across tasks.
```

> [!notation]
> - $r$ — the reward of one task episode, $r\in\{0,1\}$: the product of the check on the final database and the check on the agent's messages to the user.

## Remarks

- The paper reports 115 tasks in tau-retail and 50 in tau-airline, 165 in all (Section 4.1, Table 1).
- The codebase is modular and the paper says it is easy to add new domains to tau-bench, and to add or update database entries, rules, APIs, tasks and evaluation metrics, consistent with the existing domain data (Section 4.2).
- The user is simulated by gpt-4-0613; its state is the initial instruction plus the conversation so far, and it cannot see the agent's interaction with the API tools; the episode ends when the user issues "###STOP###" (Section 3).
- The paper formulates each task as a partially observable Markov decision process with state space, action space, observation space, transition function, reward function and instruction space, in which the state is the pair of the database state and the simulated-user state, the action space is the union of the database API actions and the messages to the user, the observation space the union of the tool outputs and the user's messages, the database transition is a deterministic Python function and the user transition samples a new message from the language model (Section 3).
- The reward is rule-based: $r = r_{\text{action}} \times r_{\text{output}}$, with $r_{\text{action}}$ checking that the final database is identical to the unique ground-truth outcome database and $r_{\text{output}}$ checking that the agent's responses to the user contain all necessary information as substrings. The paper notes that $r=1$ may be necessary but not sufficient for a successful episode, since the agent might act without the user confirmation the policy requires, and argues that the rule-based reward is fast to compute and faithful (Section 3).
- By default the paper reports the average reward across tasks, pass^1 = pass@1 = the mean of $r$, as the main metric for comparing agents (Section 3).
- The paper's ablation of removing the domain policy from the agent's system prompt costs gpt-4o 22.4 points of pass^1 on tau-airline and 4.4 points on tau-retail (Section 5.2, Table 3).
