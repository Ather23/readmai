<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import "../app.css";
  import SvelteMarkdown from "@humanspeak/svelte-markdown";

  let name = $state("");
  let question = $state("");
  let agentResponse = $state("");
  let numberOfEdits = 0;
  let isLoading = $state(false);
  let inputDiv: HTMLDivElement;

  function onTextChange() {
    numberOfEdits = numberOfEdits + 1;
    if (numberOfEdits >= 5) {
      // renderMarkdown();
      numberOfEdits = 0;
    }
    if (inputDiv) {
      question = inputDiv.textContent || "";
    }
  }

  function askAgent() {
    isLoading = true;
    agentResponse = "Thinking...";
    invoke("prompt", { prompt: question })
      .then((response) => {
        agentResponse = response as string;
        console.log(agentResponse);
      })
      .catch((error) => {
        agentResponse = "Error: " + error;
        console.error(error);
      })
      .finally(() => {
        isLoading = false;
      });
  }
</script>

<main class="w-full h-screen flex flex-col">
  <div
    class="w-3/4 h-10 font-bold text-lg dark:text-white m-3 p-2"
    contenteditable="true"
  ></div>
  <div class="flex flex-1 gap-4 overflow-hidden">
    <div class="w-1/2 flex flex-col">
      <div
        bind:this={inputDiv}
        contenteditable="true"
        class="w-full h-full p-4 dark:bg-gray-800 dark:border-gray-600 dark:text-white focus:outline-none overflow-auto"
        oninput={onTextChange}
        role="textbox"
        tabindex="0"
      >
        {question}
      </div>
    </div>

    <!-- Agent Response -->
    <div
      class="w-1/2 p-4 rounded-lg overflow-auto text-green-500 font-['Consolas']"
    >
      <SvelteMarkdown source={agentResponse} />
    </div>
  </div>

  <!-- Bottom Navigation -->
  <div class="flex-shrink-0 p-4 bg-gray-50 dark:bg-gray-900">
    <div class="flex gap-3 justify-center">
      <button
        class="px-6 py-2 bg-orange-800 text-white rounded-lg hover:bg-blue-600 transition-colors disabled:bg-blue-300 disabled:cursor-not-allowed font-['Consolas']"
        onclick={askAgent}
        disabled={isLoading}
      >
        {isLoading ? "Loading..." : "Ask"}
      </button>
    </div>
  </div>
</main>
