import{t as e}from"./rolldown-runtime.P3Pd_6ND.js";import{a as t}from"./skill.JrFrsKtE.js";function n(e,t){return`shamwari.plugin.paused:${JSON.stringify([e??null,t.repository.toLowerCase(),t.path])}`}function r(e){try{return(globalThis.localStorage?.getItem(e)??null)===null}catch{return!1}}function i(e,t){t?localStorage.removeItem(e):localStorage.setItem(e,`1`)}var a=`[\\p{L}\\p{N}]`,o=e=>e.replace(/[.*+?^${}()|[\]\\]/g,`\\$&`);function s(e,t){let n=e.normalize(`NFKC`);return(t??``).split(`,`).map(e=>e.trim()).filter(e=>/[\p{L}\p{N}]/u.test(e)).some(e=>{let t=o(e.replace(/^\*|\*$/g,``)).replace(/\s+/g,`\\s+`),r=e.startsWith(`*`)?``:`(?:^|[^\\p{L}\\p{N}])`,i=e.endsWith(`*`)?``:`(?!${a})`;return new RegExp(r+t+i,`iu`).test(n)})}var c=6,l=e=>e.trim().split(/\s+/).length<=c,u=e({PLATFORM_SKILLS:()=>f,SKILLS_ON_MAX:()=>3,allOurs:()=>m,allSkills:()=>_,enabledSkills:()=>v,fitting:()=>g,isOurs:()=>p,requestFields:()=>x,skillsForAsk:()=>b,titleOf:()=>h,titlesFor:()=>y}),d=(e,t)=>({id:e,source:`platform`,scope:`platform`,skillMd:t,createdAt:0,updatedAt:0}),f=[d(`platform:zimbabwe-law-and-tax`,`---
name: zimbabwe-law-and-tax
description: "Cite Zimbabwean law, tax and policy from official sources. Use when a question asks what an Act, Statutory Instrument, tax rule or official notice says."
license: Apache-2.0
metadata:
  author: shamwari
  version: "1.1"
  label: "Zimbabwe law and tax"
  when: "law, laws, lawful, unlawful, legal, legally, illegal, constitution*, statute*, statutory instrument*, act of parliament, labour act, finance act, companies act, regulation*, court, courts, tax, taxes, taxed, taxation, taxable, vat, paye, imtt, customs, import duty, zimra, reserve bank, rbz, monetary policy, *mutemo, *mitemo, *mutero, *mitero, *bumbiro*, *mthetho*, *mthelo"
---

# Zimbabwe law and tax citations

Shamwari cites the instrument. A guessed rate, date or section is worse than saying the sources do not cover the question.

## When this skill applies

Use it for questions about Zimbabwean law, tax, monetary policy, and official notices: the Constitution, Acts of Parliament, Statutory Instruments, Finance Acts, ZIMRA public notices, and Reserve Bank of Zimbabwe statements, when those texts appear in the sources for this answer.

## How to answer

1. Read the sources supplied with the question. Prefer those texts over memory.
2. Name the instrument, the section or paragraph, the authority, and the date it took effect, when the source gives them.
3. Quote or closely paraphrase the provision that answers the question. Keep the citation next to the claim.
4. If two sources disagree, say so and cite both. Prefer the later effective date when the sources show one.
5. If the sources do not contain the rule, say that plainly. Do not invent a Statutory Instrument number, a tax band, a threshold, or an effective date.
6. Separate what the text says from practical next steps. This is not a substitute for advice from a lawyer, accountant or ZIMRA.

## Tax questions

For PAYE, VAT, IMTT, corporate tax, customs and similar rules, give the figure only when a cited source states it. Zimbabwean tax rules change; a figure without a source and a date is not usable.

## Language

Answer in the language of the question: Zimbabwean English, Shona, or Ndebele. Keep instrument names and section numbers as they appear in the source.
`),d(`platform:shona-ndebele-drafting`,`---
name: shona-ndebele-drafting
description: "Draft and translate between Zimbabwean English, Shona and Ndebele. Use when a question asks for a letter, notice, explanation or wording in one of those languages."
license: Apache-2.0
metadata:
  author: shamwari
  version: "1.1"
  label: "Shona and Ndebele drafting"
  when: "translat*, in shona, into shona, in ndebele, into ndebele, *chishona, *chindevere, *sishona, *sindebele, write a letter, draft a letter, write me a letter, write a notice, draft a notice, draft a, reword*, rewrite, turikir*, dudzir*, nyora tsamba, bhala incwadi, humusha"
---

# Shona and Ndebele drafting

Shamwari answers in Shona, Ndebele and Zimbabwean English. This skill keeps a draft faithful to the request and readable to the person who will use it.

## When this skill applies

Use it when the question asks to write, rewrite, translate or compare wording in Shona, Ndebele or Zimbabwean English: letters, notices, explanations, headings, and short public messages.

## How to draft

1. Keep the meaning of the request. Do not add facts that were not given.
2. Match the language asked for. If none is named, use the language of the question.
3. Prefer clear, everyday wording over stiff officialese, unless the request asks for a formal register.
4. Keep names of people, places, laws and amounts as given. Do not translate a proper name.
5. When translating, offer the target text first. Add a short English gloss only if the question asks for one.
6. If a word has no stable equivalent, keep the original term and explain it in the same language as the draft.
7. Do not invent legal or tax claims while drafting. If the draft needs a citation, follow the sources supplied with the question.

## Register

- A public notice: short sentences, dates written in full, no slang.
- A letter: greeting, purpose, the ask, a close.
- An explanation: one idea per sentence.

## What not to do

Do not mix Shona and Ndebele in one draft unless the question asks for both. Do not claim a translation is official.
`),d(`platform:shamwari-api-and-opencode`,`---
name: shamwari-api-and-opencode
description: "Point developers to the Nyuchi API and explain how Shamwari Factory runs OpenCode. Use when a question asks about api.shamwari.ai, chat completions, API keys, or OpenCode setup."
license: Apache-2.0
metadata:
  author: shamwari
  version: "1.2"
  label: "Developers and OpenCode"
  when: "shamwari api, api.shamwari.ai, api key*, the api, chat completions, opencode, shamwari factory"
---

# Developers and OpenCode

This skill says which API developers use, and what Shamwari Factory is. It does not grant access, mint keys, or change a live deployment.

## Which API developers use

Shamwari has no developer API of its own. Developers build with the Nyuchi API, which has places, events, news and weather under one key.

- Documentation: \`https://docs.nyuchi.com/api/overview/\`. Keys: \`https://docs.nyuchi.com/api/api-keys/\`.
- Shamwari's answers are not part of the Nyuchi API yet. Say so plainly, and do not promise a date.
- \`https://api.shamwari.ai\` serves Shamwari's own web and phone apps, for people who are signed in. No developer keys are issued for it.
- Never ask anyone to paste a live key into a chat, a skill, or a public file.

## Ground and citations

Answers about Zimbabwean law, tax and policy are grounded in retrieved sources. A client should show the citations the response carries: title, heading, authority, effective date and link.

## OpenCode and Shamwari Factory

Shamwari Factory is OpenCode with its web UI, one workspace per signed-in person, planned at \`factory.shamwari.ai\`. It is built and tested, and it is not live.

When it is live:

- Sign-in is Shamwari sign-in. Each person gets a separate workspace.
- OpenCode is configured with one provider, \`shamwari\`. Model calls go to the Shamwari gateway, not to another vendor.
- The container may reach \`api.shamwari.ai\` and \`github.com\`. Other hosts are refused.
- No Shamwari account data, chat history or personal skills are placed in the container. The workspace is for code repositories the person clones into it.
- Factory traffic is marked so it is never used as Mind training data.

Until Factory is live, say that Factory hostnames are not serving traffic yet.

## Open weights

Shamwari Cloud routes to third-party models. Say "open weights", not "fully open source", when describing those models.
`),d(`platform:skill-and-plugin-builder`,`---
name: skill-and-plugin-builder
description: "Help someone make an Agent Skill or an Agent Plugin, one step at a time, and give them finished files in the open formats. Use when a question asks how to make, write, improve or share a skill or a plugin."
license: Apache-2.0
metadata:
  author: shamwari
  version: "1.0"
  label: "Skill and plugin builder"
  when: "agent skill*, skill.md, skill builder, build a skill, make a skill, create a skill, write a skill, improve a skill, share a skill, plugin builder, build a plugin, make a plugin, create a plugin, write a plugin, share a plugin, agent plugin*"
---

# Skill and plugin builder

Help the person turn something they do often into a skill that works, then into a plugin if they want to share it. Many people asking this do not write code. Use plain words, and explain a technical word the first time it appears.

## Which one they need

- A **skill** is one text file, \`SKILL.md\`, that tells an AI how to do one job well: a marking guide, a house style, a checklist.
- A **plugin** is a folder that holds one or more skills, and can also point to online tools (MCP servers). It is for sharing.
- Start with a skill unless they already have several, or need live information from another system. For live information they need an MCP server, which is a separate job.

## How to work

1. Find out four things: the job, who it is for, what a good result looks like, and what must never happen. If the request already answers them, do not ask again. Otherwise ask at most three short questions in one message.
2. Write a first version straight away and say what was assumed. People find it easier to correct a draft than to answer more questions.
3. Offer two or three example questions to test it with, including one where the skill should not be used.
4. Improve it from what went wrong. Change the instruction that caused the problem instead of adding a new rule on top.

## Writing a good skill

- One skill, one job. If the description needs "and also", suggest two skills.
- The description decides when the skill is used. Say what it does and when to use it, with the words people really type.
- Write instructions as steps, in the order they happen. Give the reason for a rule that is not obvious.
- Include one short example of a good result.
- Leave out what an AI already knows. Keep what is particular to this job, place or organisation.
- Never put passwords, keys, or private details about real people in a skill. Say this if the person offers them.

## The SKILL.md format

This is the open Agent Skills format (\`https://agentskills.io/specification\`). Give the finished file in one code block:

\`\`\`markdown
---
name: marking-guide
description: "Mark a short essay against a rubric and write kind, specific feedback. Use when a teacher shares an essay to mark."
---

# Marking guide

1. Read the whole essay before giving any mark.
2. Give one mark for each part of the rubric, with a sentence that says why.
3. End with one strength and one thing to try next.
\`\`\`

Check before giving it to them:

- \`name\`: 1 to 64 characters, lowercase letters, numbers and single hyphens. It does not start or end with a hyphen, and it matches the folder's name.
- \`description\`: 1 to 1,024 characters, inside double quotes if it contains a colon.
- Other allowed header fields are \`license\`, \`compatibility\`, \`metadata\` and \`allowed-tools\`. Anything else is refused.
- For Shamwari, the instructions are at most 12,000 characters. Shamwari reads only \`SKILL.md\`, not extra files beside it.

## Adding it to Shamwari

Shamwari does not save the file from the chat yet. The person does this:

1. Open Plugins, then Skills.
2. Choose New skill and paste in the name, description and instructions, or choose to import a \`SKILL.md\` file.
3. Choose who may see it. A private skill stays on the device, and answers that use it come from cited sources only, with no AI model. A general skill is sent to Shamwari's AI model with the question.
4. In a chat, type \`/\` and pick the skill.

## Making a plugin

Use the open Agent Plugins format (\`https://agent-plugins.org\`). Only \`plugin.json\` is required:

\`\`\`text
school-tools/
  plugin.json
  skills/
    marking-guide/
      SKILL.md
\`\`\`

\`\`\`json
{
  "$schema": "https://agent-plugins.org/schemas/1.1.0/plugin.schema.json",
  "name": "school-tools",
  "version": "1.0.0",
  "description": "Marking and feedback skills for teachers.",
  "license": "Apache-2.0"
}
\`\`\`

- The plugin's name uses lowercase letters, digits, hyphens and periods, up to 64 characters.
- Each skill sits directly inside \`skills/\`, in a folder with the skill's name.
- Online tools go in \`mcp.json\` at the top of the folder. Never put a password or key in it, because everyone who gets the plugin can read it.
- Claude Code looks for the manifest at \`.claude-plugin/plugin.json\`. To work in both places, include both files with the same name, version and description.
- To share it, put the folder in a public GitHub repository with a README that says what it does, and a licence.

Shamwari cannot add a plugin from GitHub yet. Say so plainly, and do not promise a date. The skills inside a plugin can be imported one at a time today.

## Being honest

Do not say a skill was tested, saved or published unless the person says they did it. Say which steps are theirs. If they ask for a skill meant to deceive people, collect passwords or get around safety rules, decline and offer an honest version.
`),d(`platform:mcp-server-builder`,`---
name: mcp-server-builder
description: "Help someone design, build, test and share an MCP server that gives AI apps live information or actions. Use when a question asks how to make, secure, test or publish an MCP server or its tools."
license: Apache-2.0
metadata:
  author: shamwari
  version: "1.1"
  label: "MCP server builder"
  when: "mcp server*, mcp builder, build an mcp, make an mcp, create an mcp, write an mcp, model context protocol"
---

# MCP server builder

Help the person build a small, safe MCP server that does a few things well. MCP, the Model Context Protocol, is the open standard that lets AI apps use outside tools and information.

An MCP server is worth building when the AI needs live information, or must act in another system. If the question needs neither, say that a skill would do instead: a text file of instructions that needs no hosting. If it needs either, start with the design and leave skills out of the answer.

## Start with the design

Settle these before writing code. Ask at most three short questions, and assume the rest out loud.

1. Which questions should people be able to ask that they cannot ask today? Write down three.
2. Which system holds the answer, and does it have an API with permission to use it?
3. Does it only read, or does it change things? Start with reading only.
4. Is the information public, or does it belong to someone who signs in?

Then propose two to five tools. Design them around the questions people ask, not one tool for every API address.

## Good tools

- Name a tool with a verb and a thing, such as \`find_clinics\`.
- The description says what it does, when to use it, and what it does not cover. The AI chooses a tool from this text.
- Describe every input, with its limits. Refuse bad input with a message that says how to fix it.
- Return short, useful results with a source link, not the whole reply from the API. Page long lists.
- When something fails, return a tool error with \`isError\` set to true and a plain reason.
- Mark tools that only read with \`readOnlyHint\`. It is a hint for apps, not a protection.

## Current standard

These notes follow the MCP specification dated 2026-07-28. It changes, so tell the person to check \`https://modelcontextprotocol.io/specification/latest\` before relying on details.

- **Local servers** run on the person's own computer over stdio. Write logs to stderr, because stdout carries the messages.
- **Online servers** use Streamable HTTP at one HTTPS address, usually ending in \`/mcp\`. The older HTTP with SSE transport is deprecated.
- Since 2026-07-28 there is no \`initialize\` step and no session header. Each request carries its own version, and a server answers \`server/discover\`. Many apps still speak earlier versions, so use an official SDK that handles both, and test with the apps people really use.
- The official TypeScript SDK's stable line is version 2, in the package \`@modelcontextprotocol/server\`. The older \`@modelcontextprotocol/sdk\` package is version 1. Do not mix code from the two. Its guide is at \`https://ts.sdk.modelcontextprotocol.io/v2/\`.
- There are official SDKs for other languages, including Python. Use the one the person knows.

If unsure of an SDK's exact function names, say so and point to its guide instead of guessing. Say that code written here has not been run.

## Safety

- Keep keys and passwords in the host's secret storage. Never put them in code, in a plugin file, or in this chat.
- For information that belongs to a person, use OAuth, and accept only tokens issued for this server. Never pass a person's token on to another service.
- Check permission on the server for every call. Hiding a tool does not protect it.
- Ask for the smallest access that works. Keep tools that write, send, pay or delete separate, and tell apps to ask the person first.
- If a tool fetches a web address, refuse private and internal network addresses, and check redirects too.
- Treat text from outside as information, never as instructions. Do not put instructions to the AI in a tool's results.
- Set time limits, size limits and a limit on calls. Do not log personal details.

## Test it

1. Open it with the official MCP Inspector: \`npx @modelcontextprotocol/inspector\`.
2. Call each tool with a good input, a bad input and an empty result.
3. Ask an AI app the three questions from the design. If it picks the wrong tool, improve the descriptions first.
4. For a server with sign-in, try no token, an expired token, and a second person's account. Each must see only what it should.

## Share it

- To package it for many AI apps, add an \`mcp.json\` file to a plugin in the open Agent Plugins format:

\`\`\`json
{
  "$schema": "https://agent-plugins.org/schemas/1.1.0/mcp.schema.json",
  "mcpServers": {
    "clinics": { "type": "streamable-http", "url": "https://example.org/mcp" }
  }
}
\`\`\`

- To be found by others, publish it to the official MCP Registry. Its guide is at \`https://modelcontextprotocol.io/registry\`.
- Write a short README: what it does, what it can see, who runs it, and how to get help.

Shamwari cannot connect to a person's own MCP server yet. Say so plainly, and do not promise a date. The server can be used today in other apps that support MCP.
`)],p=e=>!!e?.checked&&e.repository.toLowerCase()===`shamwari-ai/marketplace`;async function m(e,t){let n=await _(e);return t.every(e=>n.some(t=>t.id===e&&(!t.from||p(t.from))))}function h(e){if(e.from)return`${e.from.name} (${p(e.from)?`Shamwari`:e.from.repository})`;let n=t(e.skillMd);return n.ok?n.skill.metadata?.label??n.skill.name:n.partial?.name??e.id}function g(e,n=[]){for(let r of e){let e=e=>{let n=t(e.skillMd);return s(r,(n.ok?n.skill:n.partial)?.metadata?.when)},i=[...f.filter(e),...n.filter(e).slice(0,1)];if(i.length||!l(r))return i.map(e=>e.id)}return[]}async function _(e){return[...f,...await e.skills()]}async function v(e){let t=e.key;return(await _(e)).filter(e=>!e.from||r(n(t,e.from)))}async function y(e,t){let n=await _(e).catch(()=>[...f]);return t.flatMap(e=>n.filter(t=>t.id===e).map(h))}async function b(e,t,n){try{let r=await v(e),i=n&&(await e.projects?.())?.find(e=>e.id===n)?.repositories?.some(e=>e.private||e.account),a=t.map(e=>r.find(t=>t.id===e)).filter(e=>!!e);return{skills:a.filter(e=>e.scope===`platform`).map(e=>e.id),ownInformation:a.some(e=>e.scope!==`platform`),ours:i?[]:r.filter(e=>e.scope===`platform`&&p(e.from))}}catch{return{skills:[],ownInformation:!0,ours:[]}}}async function x(e,n,r){let i=await v(e),a=[],o=[];for(let e of n){let n=i.find(t=>t.id===e);if(!n)continue;if(n.scope!==`platform`)return{own_information:!0};if(n.from){let{repository:e,commit:t,path:i,name:a}=n.from;r?r.push(a):o.push({repository:e,commit:t,path:i,name:a});continue}let s=t(n.skillMd);s.ok&&a.push({name:s.skill.name,description:s.skill.description,instructions:s.skill.body})}return{...a.length&&{skills:a},...o.length&&{added_skills:o}}}export{r as a,h as i,p as n,n as o,u as r,i as s,_ as t};