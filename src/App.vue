<template>
  <main class="h-screen w-screen flex flex-col bg-white dark:bg-gray-900 text-gray-900 dark:text-gray-100 transition-colors duration-200 overflow-hidden font-sans">
    
    <header class="flex-shrink-0 px-8 py-5 border-b border-gray-200 dark:border-gray-800 flex justify-between items-center bg-gray-50 dark:bg-gray-900">
      <div>
        <h1 class="text-2xl font-black tracking-tight text-blue-600 dark:text-blue-400">
          PhotoRec GUI
        </h1>
        <p class="text-gray-500 dark:text-gray-400 text-xs font-medium uppercase tracking-widest mt-1">
          V1.1 - Récupération de données simplifiée pour tous !
        </p>
      </div>
      
      <button @click="toggleDarkMode" class="relative inline-flex h-7 w-14 items-center rounded-full bg-gray-200 dark:bg-gray-700 transition-colors focus:outline-none focus:ring-2 focus:ring-blue-500 focus:ring-offset-2 dark:focus:ring-offset-gray-900 shadow-inner">
        <span class="sr-only">Changer le thème</span>
        <span :class="isDarkMode ? 'translate-x-7 bg-blue-500' : 'translate-x-1 bg-white'" class="inline-flex h-6 w-6 transform items-center justify-center rounded-full shadow transition-transform duration-200 ease-in-out">
            <svg v-if="!isDarkMode" xmlns="http://www.w3.org/2000/svg" class="h-4 w-4 text-yellow-500" viewBox="0 0 20 20" fill="currentColor"><path fill-rule="evenodd" d="M10 2a1 1 0 011 1v1a1 1 0 11-2 0V3a1 1 0 011-1zm4 8a4 4 0 11-8 0 4 4 0 018 0zm-.464 4.95l.707.707a1 1 0 001.414-1.414l-.707-.707a1 1 0 00-1.414 1.414zm2.12-10.607a1 1 0 010 1.414l-.706.707a1 1 0 11-1.414-1.414l.707-.707a1 1 0 011.414 0zM17 11a1 1 0 100-2h-1a1 1 0 100 2h1zm-7 4a1 1 0 011 1v1a1 1 0 11-2 0v-1a1 1 0 011-1zM5.05 6.464A1 1 0 106.465 5.05l-.708-.707a1 1 0 00-1.414 1.414l.707.707zm1.414 8.486l-.707.707a1 1 0 01-1.414-1.414l.707-.707a1 1 0 011.414 1.414zM4 11a1 1 0 100-2H3a1 1 0 000 2h1z" clip-rule="evenodd" /></svg>
            <svg v-else xmlns="http://www.w3.org/2000/svg" class="h-4 w-4 text-white" viewBox="0 0 20 20" fill="currentColor"><path d="M17.293 13.293A8 8 0 016.707 2.707a8.001 8.001 0 1010.586 10.586z" /></svg>
        </span>
      </button>
    </header>

    <div class="flex-1 overflow-y-auto p-8">
      <div class="max-w-4xl mx-auto">
        
        <section v-if="phase === 'idle'" class="space-y-10 animate-fade-in">
          
          <div class="space-y-3">
            <label class="text-sm font-bold uppercase tracking-wider text-gray-500 dark:text-gray-400">1. Disque Source</label>
            <div class="grid grid-cols-2 sm:grid-cols-3 md:grid-cols-4 gap-4">
              <div v-for="disk in disks" :key="disk.mount_point"
                   @click="selectedDrive = disk.mount_point"
                   :class="['cursor-pointer relative p-4 rounded-xl border-2 transition-all flex flex-col items-center justify-center gap-2 group',
                            selectedDrive === disk.mount_point ? 'border-blue-500 bg-blue-50 dark:bg-blue-900/20 shadow-md' : 'border-gray-200 dark:border-gray-800 hover:border-blue-300 dark:hover:border-gray-600 bg-white dark:bg-gray-800']">
                
                <svg xmlns="http://www.w3.org/2000/svg" :class="['h-8 w-8 transition-colors', selectedDrive === disk.mount_point ? 'text-blue-500' : 'text-gray-400 dark:text-gray-500 group-hover:text-blue-400']" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M5 8h14M5 8a2 2 0 110-4h14a2 2 0 110 4M5 8v10a2 2 0 002 2h10a2 2 0 002-2V8m-9 4h4" /></svg>
                
                <div class="text-center">
                  <span class="block font-bold text-gray-800 dark:text-gray-200">{{ disk.mount_point }}</span>
                  <span class="block text-xs text-gray-500 dark:text-gray-400">{{ (disk.total_space / 1e9).toFixed(0) }} Go</span>
                </div>
                
                <div v-if="selectedDrive === disk.mount_point" class="absolute -top-2 -right-2 bg-blue-500 text-white rounded-full p-1 shadow-sm">
                  <svg xmlns="http://www.w3.org/2000/svg" class="h-3 w-3" viewBox="0 0 20 20" fill="currentColor"><path fill-rule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clip-rule="evenodd" /></svg>
                </div>
              </div>
            </div>
          </div>

          <div class="space-y-3">
            <label class="text-sm font-bold uppercase tracking-wider text-gray-500 dark:text-gray-400">2. Destination de sauvegarde</label>
            <div class="flex items-stretch w-full shadow-sm rounded-xl overflow-hidden border-2 focus-within:border-blue-500 focus-within:ring-4 focus-within:ring-blue-500/20 transition-all border-gray-200 dark:border-gray-800">
              
              <input type="text" v-model="targetDir" placeholder="Cliquez sur l'icône pour choisir un dossier..." 
                     class="flex-1 p-4 bg-white dark:bg-gray-800 text-gray-900 dark:text-gray-100 outline-none" />
              
              <button @click="chooseFolder" class="px-6 bg-gray-100 dark:bg-gray-800 border-l-2 border-gray-200 dark:border-gray-700 hover:bg-blue-50 dark:hover:bg-gray-700 text-blue-600 dark:text-blue-400 font-bold flex items-center gap-2 transition-colors">
                <svg xmlns="http://www.w3.org/2000/svg" class="h-6 w-6" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M3 7v10a2 2 0 002 2h14a2 2 0 002-2V9a2 2 0 00-2-2h-6l-2-2H5a2 2 0 00-2 2z" /></svg>
                Parcourir
              </button>
            </div>
          </div>

          <div class="space-y-3">
            <label class="text-sm font-bold uppercase tracking-wider text-gray-500 dark:text-gray-400">3. Mode d'analyse</label>
            <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
              <label :class="['cursor-pointer relative p-5 rounded-xl border-2 transition-all duration-300 flex items-start gap-4', scanMode === 'default' ? 'border-blue-500 bg-blue-50/50 dark:bg-blue-900/10' : 'border-gray-200 dark:border-gray-800 bg-white dark:bg-gray-800 hover:border-gray-300 dark:hover:border-gray-700']">
                <input type="radio" v-model="scanMode" value="default" class="hidden">
                <div :class="['p-3 rounded-lg', scanMode === 'default' ? 'bg-blue-500 text-white' : 'bg-gray-100 dark:bg-gray-700 text-gray-400']">
                  <svg xmlns="http://www.w3.org/2000/svg" class="h-6 w-6" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M13 10V3L4 14h7v7l9-11h-7z" /></svg>
                </div>
                <div>
                  <span class="font-bold block text-lg mb-1">Mode Rapide</span>
                  <span class="text-sm text-gray-500 dark:text-gray-400 leading-tight">Photos, Vidéos et Documents courants.</span>
                </div>
              </label>

              <label :class="['cursor-pointer relative p-5 rounded-xl border-2 transition-all duration-300 flex items-start gap-4', scanMode === 'custom' ? 'border-purple-500 bg-purple-50/50 dark:bg-purple-900/10' : 'border-gray-200 dark:border-gray-800 bg-white dark:bg-gray-800 hover:border-gray-300 dark:hover:border-gray-700']">
                <input type="radio" v-model="scanMode" value="custom" class="hidden">
                 <div :class="['p-3 rounded-lg', scanMode === 'custom' ? 'bg-purple-500 text-white' : 'bg-gray-100 dark:bg-gray-700 text-gray-400']">
                  <svg xmlns="http://www.w3.org/2000/svg" class="h-6 w-6" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 6V4m0 2a2 2 0 100 4m0-4a2 2 0 110 4m-6 8a2 2 0 100-4m0 4a2 2 0 110-4m0 4v2m0-6V4m6 6v10m6-2a2 2 0 100-4m0 4a2 2 0 110-4m0 4v2m0-6V4" /></svg>
                </div>
                <div>
                  <span class="font-bold block text-lg mb-1">Mode Expert</span>
                  <span class="text-sm text-gray-500 dark:text-gray-400 leading-tight">Configuration avancée pour Linux ou types spécifiques.</span>
                </div>
              </label>
            </div>
          </div>

          <div v-if="scanMode === 'custom'" class="bg-gray-50 dark:bg-gray-800/50 rounded-xl p-6 border border-gray-200 dark:border-gray-700 space-y-5 animate-fade-in-down">
            <div>
               <label class="text-xs font-bold uppercase tracking-wider text-gray-500 mb-2 block">Format du disque source</label>
               <div class="flex gap-2">
                 <button @click="isExtFs = false" :class="['flex-1 py-2 rounded-lg text-sm font-bold transition-all border', !isExtFs ? 'bg-white dark:bg-gray-700 border-gray-300 dark:border-gray-600 text-gray-900 dark:text-white shadow-sm' : 'border-transparent text-gray-500 hover:bg-gray-200 dark:hover:bg-gray-700']">Windows / Mac</button>
                 <button @click="isExtFs = true" :class="['flex-1 py-2 rounded-lg text-sm font-bold transition-all border', isExtFs ? 'bg-white dark:bg-gray-700 border-gray-300 dark:border-gray-600 text-gray-900 dark:text-white shadow-sm' : 'border-transparent text-gray-500 hover:bg-gray-200 dark:hover:bg-gray-700']">Linux (Ext)</button>
               </div>
            </div>
            <div>
              <label class="text-xs font-bold uppercase tracking-wider text-gray-500 mb-3 block">Fichiers Ciblés</label>
              <div class="grid grid-cols-2 sm:grid-cols-4 gap-3">
                <label v-for="ext in ['jpg', 'png', 'mov', 'pdf', 'doc', 'zip', 'txt', 'mp3']" :key="ext" 
                       :class="['flex items-center gap-3 p-3 rounded-lg border transition-all cursor-pointer', selectedExtensions.includes(ext) ? 'bg-white dark:bg-gray-700 border-purple-400 text-gray-900 dark:text-white shadow-sm' : 'bg-transparent border-gray-200 dark:border-gray-700 text-gray-500']">
                  <input type="checkbox" :value="ext" v-model="selectedExtensions" class="w-4 h-4 text-purple-600 rounded">
                  <span class="uppercase font-bold text-sm">{{ ext === 'mov' ? 'VIDÉO' : ext }}</span>
                </label>
              </div>
            </div>
          </div>

          <button @click="startRecovery" :disabled="!selectedDrive || !targetDir" 
                  class="w-full bg-blue-600 hover:bg-blue-700 disabled:bg-gray-300 dark:disabled:bg-gray-700 text-white font-bold py-4 rounded-xl transition-all shadow-lg hover:shadow-blue-500/30 text-lg flex justify-center items-center gap-2">
            Lancer la récupération
          </button>
        </section>

        <section v-else class="max-w-2xl mx-auto mt-10 space-y-8 text-center animate-fade-in">
          <div>
            <h2 class="text-3xl font-black text-gray-900 dark:text-white mb-2">
              {{ phaseTitle }}
            </h2>
            <p class="text-gray-500 dark:text-gray-400 font-medium">
              {{ currentStatus }}
            </p>
          </div>

          <div v-if="phase === 'error'" class="bg-red-50 dark:bg-red-900/20 border border-red-200 dark:border-red-800 text-red-700 dark:text-red-300 rounded-xl p-4 text-sm text-left whitespace-pre-line">
            {{ scanError }}
          </div>
          
          <div v-if="phase !== 'error'" class="relative w-full h-12 bg-gray-200 dark:bg-gray-800 rounded-full overflow-hidden shadow-inner">
            <div class="h-full bg-blue-500 transition-all duration-500 ease-out" :style="{ width: scanProgress + '%' }"></div>
            <div class="absolute inset-0 flex items-center justify-center text-xl font-black text-gray-900 dark:text-white mix-blend-overlay">
              {{ scanProgress }}%
            </div>
          </div>
          
          <div class="bg-gray-50 dark:bg-gray-800 p-8 rounded-2xl border border-gray-200 dark:border-gray-700">
            <p class="text-6xl font-black text-gray-900 dark:text-white flex items-center justify-center gap-4">
              <span class="text-blue-500">📁</span> 
              {{ filesRecovered.toLocaleString('fr-FR') }} 
            </p>
            <p class="text-gray-500 uppercase font-bold tracking-widest text-sm mt-4">Fichiers récupérés</p>
          </div>

          <div class="pt-6 space-y-4">
            <button v-if="phase === 'running'" @click="stopRecovery" class="w-full bg-red-100 hover:bg-red-500 text-red-600 hover:text-white font-bold py-4 rounded-xl transition-all border border-red-200 hover:border-red-500">
              Arrêter l'analyse
            </button>
            
            <template v-else>
              <button @click="openFolderDir" class="w-full bg-green-500 hover:bg-green-600 text-white font-bold py-4 rounded-xl transition-all shadow-lg shadow-green-500/20 text-lg flex items-center justify-center gap-2">
                📂 Accéder aux fichiers
              </button>
              <button @click="resetApp" class="w-full bg-gray-200 dark:bg-gray-800 hover:bg-gray-300 dark:hover:bg-gray-700 text-gray-800 dark:text-white font-bold py-4 rounded-xl transition-all">
                Nouvelle analyse
              </button>
            </template>
          </div>
        </section>

      </div>
    </div>
  </main>
</template>

<script setup lang="ts">
import { ref, onMounted, watch, computed } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
// NOUVEAU : Import de l'API de dialogue native
import { open } from "@tauri-apps/plugin-dialog";

// --- GESTION DU DARK MODE ---
const isDarkMode = ref(localStorage.getItem('darkMode') === 'true' || window.matchMedia('(prefers-color-scheme: dark)').matches);

function toggleDarkMode() {
  isDarkMode.value = !isDarkMode.value;
  localStorage.setItem('darkMode', isDarkMode.value.toString());
  applyTheme();
}

function applyTheme() {
  if (isDarkMode.value) {
    document.documentElement.classList.add('dark');
  } else {
    document.documentElement.classList.remove('dark');
  }
}

onMounted(() => {
  applyTheme();
});
// ---------------------------

interface DiskInfo {
  name: string;
  mount_point: string;
  total_space: number;
  available_space: number;
  is_removable: boolean;
}

const disks = ref<DiskInfo[]>([]);
const selectedDrive = ref("");

const targetDir = ref(localStorage.getItem("photorec_targetDir") || "");
watch(targetDir, (newVal) => { localStorage.setItem("photorec_targetDir", newVal); });

// NOUVEAU : Fonction pour ouvrir l'explorateur de dossier natif !
async function chooseFolder() {
  try {
    const selected = await open({
      directory: true, // On veut sélectionner un dossier, pas un fichier
      multiple: false,
      title: "Sélectionner le dossier de destination"
    });
    
    // Si l'utilisateur a bien sélectionné un dossier (et n'a pas annulé)
    if (selected && typeof selected === 'string') {
      targetDir.value = selected;
    }
  } catch (error) {
    console.error("Erreur lors de la sélection du dossier", error);
  }
}

const scanMode = ref("default");
const isExtFs = ref(false); 
const selectedExtensions = ref(['jpg', 'png', 'mov', 'pdf', 'doc', 'zip', 'txt', 'mp3']);

// 'idle' | 'running' | 'done' | 'stopped' | 'error'
const phase = ref<'idle' | 'running' | 'done' | 'stopped' | 'error'>('idle');
const scanError = ref("");
const scanProgress = ref(0);
const filesRecovered = ref(0);
const currentStatus = ref("Prêt à scanner");

const phaseTitle = computed(() => {
  switch (phase.value) {
    case 'done': return 'Mission Accomplie !';
    case 'stopped': return 'Analyse interrompue';
    case 'error': return 'Oups, un problème...';
    default: return 'Analyse en cours...';
  }
});

async function refreshDisks() {
  try {
    disks.value = await invoke("get_disks");
    if (disks.value.length > 0) {
      selectedDrive.value = disks.value[0].mount_point;
    }
  } catch (error) {
    console.error("Erreur disques:", error);
  }
}

async function startRecovery() {
  if (!selectedDrive.value || !targetDir.value) return;

  let finalExts = selectedExtensions.value;
  let finalIsExt = isExtFs.value;

  if (scanMode.value === "default") {
    finalExts = ['jpg', 'png', 'mov', 'pdf', 'doc', 'zip', 'txt', 'mp3'];
    finalIsExt = false;
  } else if (finalExts.length === 0) {
    alert("Veuillez sélectionner au moins un type de fichier !");
    return;
  }

  scanProgress.value = 0;
  filesRecovered.value = 0;
  scanError.value = "";
  currentStatus.value = "Initialisation du moteur...";
  phase.value = 'running';

  try {
    await invoke("run_photorec", { 
      drive: selectedDrive.value, 
      targetDir: targetDir.value,
      isExt: finalIsExt,
      extensions: finalExts
    });
  } catch (error) {
    phase.value = 'error';
    scanError.value = String(error);
    currentStatus.value = "L'analyse n'a pas pu démarrer.";
  }
}

async function stopRecovery() {
  currentStatus.value = "Interruption en cours...";
  await invoke("stop_photorec");
}

async function openFolderDir() {
  try {
    await invoke("open_folder", { path: targetDir.value });
  } catch (error) {
    console.error("Impossible d'ouvrir le dossier", error);
  }
}

function resetApp() {
  phase.value = 'idle';
  scanProgress.value = 0;
  filesRecovered.value = 0;
  scanError.value = "";
  currentStatus.value = "Prêt à scanner";
}

onMounted(async () => {
  await refreshDisks();

  await listen<{ percentage: number; files: number; eta: string }>('photorec-progress', (event) => {
    scanProgress.value = event.payload.percentage;
    filesRecovered.value = event.payload.files;
    currentStatus.value = `Temps restant estimé : ${event.payload.eta}`;
  });

  await listen('photorec-done', () => {
    phase.value = 'done';
    scanProgress.value = 100;
    currentStatus.value = "Scan terminé. Données sécurisées.";
  });

  await listen('photorec-stopped', () => {
    phase.value = 'stopped';
    currentStatus.value = "Analyse arrêtée. Les fichiers déjà récupérés sont conservés.";
  });

  await listen<{ message: string }>('photorec-failed', (event) => {
    phase.value = 'error';
    scanError.value = event.payload.message;
    currentStatus.value = "L'analyse s'est arrêtée sur une erreur.";
  });
});
</script>

<style>
@keyframes fadeInUp {
  from { opacity: 0; transform: translateY(10px); }
  to { opacity: 1; transform: translateY(0); }
}
@keyframes fadeInDown {
  from { opacity: 0; transform: translateY(-10px); }
  to { opacity: 1; transform: translateY(0); }
}
.animate-fade-in { animation: fadeInUp 0.3s ease-out forwards; }
.animate-fade-in-down { animation: fadeInDown 0.3s ease-out forwards; }
.mix-blend-overlay { mix-blend-mode: overlay; }
</style>