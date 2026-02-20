<template>
  <main class="min-h-screen bg-gray-100 dark:bg-gray-900 text-gray-800 dark:text-gray-100 p-6 font-sans flex items-center justify-center">
    
    <div class="w-full max-w-2xl bg-white dark:bg-gray-800 rounded-2xl shadow-xl overflow-hidden transition-colors duration-300">
      
      <header class="bg-blue-600 dark:bg-blue-800 p-6 text-center text-white">
        <h1 class="text-3xl font-extrabold tracking-tight">Data Rescue GUI</h1>
        <p class="text-blue-100 mt-1 text-sm">Interface graphique propulsée par PhotoRec</p>
      </header>

      <div class="p-8">
        
        <section v-if="!isScanning" class="space-y-6">
          
          <div>
            <label class="block text-sm font-semibold mb-2">Disque à analyser :</label>
            <select v-model="selectedDrive" class="w-full p-3 rounded-lg border border-gray-300 dark:border-gray-600 bg-gray-50 dark:bg-gray-700 focus:ring-2 focus:ring-blue-500 outline-none transition-shadow">
              <option v-for="disk in disks" :key="disk.mount_point" :value="disk.mount_point">
                {{ disk.name }} ({{ disk.mount_point }}) - {{ (disk.total_space / 1e9).toFixed(2) }} Go
              </option>
            </select>
          </div>

          <div>
            <label class="block text-sm font-semibold mb-2">Dossier de sauvegarde :</label>
            <input type="text" v-model="targetDir" placeholder="Ex: C:\Users\Public\Downloads\testrecup" 
                   class="w-full p-3 rounded-lg border border-gray-300 dark:border-gray-600 bg-gray-50 dark:bg-gray-700 focus:ring-2 focus:ring-blue-500 outline-none transition-shadow" />
          </div>

          <div class="bg-gray-50 dark:bg-gray-750 border border-gray-200 dark:border-gray-700 rounded-xl p-5">
            <label class="block text-sm font-semibold mb-3">Mode d'analyse :</label>
            <div class="flex flex-col sm:flex-row gap-4">
              <label class="flex items-center gap-2 cursor-pointer bg-white dark:bg-gray-800 p-3 rounded-lg shadow-sm border border-gray-200 dark:border-gray-600 flex-1 hover:border-blue-400 transition-colors">
                <input type="radio" v-model="scanMode" value="default" class="text-blue-600 w-4 h-4" /> 
                <span>🚀 Classique</span>
              </label>
              <label class="flex items-center gap-2 cursor-pointer bg-white dark:bg-gray-800 p-3 rounded-lg shadow-sm border border-gray-200 dark:border-gray-600 flex-1 hover:border-blue-400 transition-colors">
                <input type="radio" v-model="scanMode" value="custom" class="text-blue-600 w-4 h-4" /> 
                <span>⚙️ Personnalisé</span>
              </label>
            </div>
          </div>

          <div v-if="scanMode === 'custom'" class="border-l-4 border-blue-500 pl-4 space-y-4 animate-fade-in">
            <div>
              <label class="block text-sm font-semibold mb-2">Système de Fichiers cible :</label>
              <select v-model="isExtFs" class="w-full p-2 rounded-lg border border-gray-300 dark:border-gray-600 bg-white dark:bg-gray-700 text-sm">
                <option :value="false">Windows / Mac (NTFS, FAT32, exFAT, HFS+)</option>
                <option :value="true">Linux (Ext2, Ext3, Ext4)</option>
              </select>
            </div>

            <div>
              <label class="block text-sm font-semibold mb-2">Fichiers à récupérer :</label>
              <div class="grid grid-cols-1 sm:grid-cols-2 gap-3 bg-gray-50 dark:bg-gray-700 p-4 rounded-lg text-sm">
                <label class="flex items-center gap-2 cursor-pointer hover:text-blue-500"><input type="checkbox" value="jpg" v-model="selectedExtensions" class="rounded text-blue-600"> Images JPG</label>
                <label class="flex items-center gap-2 cursor-pointer hover:text-blue-500"><input type="checkbox" value="png" v-model="selectedExtensions" class="rounded text-blue-600"> Images PNG</label>
                <label class="flex items-center gap-2 cursor-pointer hover:text-blue-500"><input type="checkbox" value="mov" v-model="selectedExtensions" class="rounded text-blue-600"> Vidéos (MP4/MOV)</label>
                <label class="flex items-center gap-2 cursor-pointer hover:text-blue-500"><input type="checkbox" value="pdf" v-model="selectedExtensions" class="rounded text-blue-600"> Documents PDF</label>
                <label class="flex items-center gap-2 cursor-pointer hover:text-blue-500"><input type="checkbox" value="doc" v-model="selectedExtensions" class="rounded text-blue-600"> Word/Excel anciens</label>
                <label class="flex items-center gap-2 cursor-pointer hover:text-blue-500"><input type="checkbox" value="zip" v-model="selectedExtensions" class="rounded text-blue-600"> ZIP & Office modernes</label>
                <label class="flex items-center gap-2 cursor-pointer hover:text-blue-500"><input type="checkbox" value="txt" v-model="selectedExtensions" class="rounded text-blue-600"> Fichiers Textes</label>
                <label class="flex items-center gap-2 cursor-pointer hover:text-blue-500"><input type="checkbox" value="mp3" v-model="selectedExtensions" class="rounded text-blue-600"> Musique MP3</label>
              </div>
            </div>
          </div>

          <button @click="startRecovery" :disabled="!selectedDrive || !targetDir" 
                  class="w-full bg-blue-600 hover:bg-blue-700 text-white font-bold py-3 px-4 rounded-xl transition-colors disabled:bg-gray-400 dark:disabled:bg-gray-600 disabled:cursor-not-allowed shadow-md hover:shadow-lg">
            Démarrer la Récupération
          </button>
        </section>

        <section v-else class="space-y-6 animate-fade-in text-center">
          <h2 class="text-2xl font-bold">{{ scanProgress === 100 ? 'Récupération terminée !' : 'Analyse en cours...' }}</h2>
          
          <div class="relative w-full h-8 bg-gray-200 dark:bg-gray-700 rounded-full overflow-hidden shadow-inner">
            <div class="absolute top-0 left-0 h-full bg-gradient-to-r from-blue-500 to-green-400 transition-all duration-300 ease-out" 
                 :style="{ width: scanProgress + '%' }"></div>
            <div class="absolute inset-0 flex items-center justify-center text-sm font-bold text-gray-800 dark:text-white drop-shadow-md mix-blend-hard-light">
              {{ scanProgress }}%
            </div>
          </div>
          
          <div class="bg-gray-50 dark:bg-gray-700 p-4 rounded-xl shadow-sm inline-block w-full">
            <p class="text-gray-500 dark:text-gray-300 italic text-sm mb-2">{{ currentStatus }}</p>
            <p class="text-3xl font-black text-gray-800 dark:text-gray-100 flex items-center justify-center gap-2">
              <span>📁</span> {{ filesRecovered.toLocaleString('fr-FR') }} <span class="text-lg font-normal text-gray-500 dark:text-gray-400">fichiers</span>
            </p>
          </div>

          <div class="pt-4 space-y-3">
            <button v-if="scanProgress < 100" @click="stopRecovery" 
                    class="w-full bg-red-500 hover:bg-red-600 text-white font-bold py-3 px-4 rounded-xl transition-colors shadow-md hover:shadow-lg">
              Arrêter l'analyse
            </button>
            
            <template v-else>
              <button @click="openFolder" 
                      class="w-full bg-green-500 hover:bg-green-600 text-white font-bold py-3 px-4 rounded-xl transition-colors shadow-md hover:shadow-lg flex items-center justify-center gap-2">
                <span>📂</span> Ouvrir le dossier
              </button>
              <button @click="resetApp" 
                      class="w-full bg-gray-600 hover:bg-gray-700 text-white font-bold py-3 px-4 rounded-xl transition-colors shadow-md hover:shadow-lg">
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
import { ref, onMounted, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

interface DiskInfo {
  name: string;
  mount_point: string;
  total_space: number;
  available_space: number;
  is_removable: boolean;
}

const disks = ref<DiskInfo[]>([]);
const selectedDrive = ref("");

const targetDir = ref(localStorage.getItem("photorec_targetDir") || "C:\\Users\\Public\\Downloads\\testrecup");
watch(targetDir, (newVal) => { localStorage.setItem("photorec_targetDir", newVal); });

const scanMode = ref("default");
const isExtFs = ref(false); 
const selectedExtensions = ref(['jpg', 'png', 'mov', 'pdf', 'doc', 'zip', 'txt', 'mp3']);

const isScanning = ref(false);
const scanProgress = ref(0);
const filesRecovered = ref(0);
const currentStatus = ref("Prêt à scanner");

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

  isScanning.value = true;
  scanProgress.value = 0;
  filesRecovered.value = 0;
  currentStatus.value = "Initialisation du scan...";

  try {
    await invoke("run_photorec", { 
      drive: selectedDrive.value, 
      targetDir: targetDir.value,
      isExt: finalIsExt,
      extensions: finalExts
    });
  } catch (error) {
    currentStatus.value = "Erreur : " + error;
    isScanning.value = false;
  }
}

async function stopRecovery() {
  currentStatus.value = "Arrêt... Déverrouillage des fichiers...";
  await invoke("stop_photorec");
}

async function openFolder() {
  try {
    await invoke("open_folder", { path: targetDir.value });
  } catch (error) {
    console.error("Impossible d'ouvrir le dossier", error);
  }
}

function resetApp() {
  isScanning.value = false;
  scanProgress.value = 0;
  filesRecovered.value = 0;
  currentStatus.value = "Prêt à scanner";
}

onMounted(async () => {
  await refreshDisks();

  await listen<{ percentage: number; files: number; eta: string }>('photorec-progress', (event) => {
    scanProgress.value = event.payload.percentage;
    filesRecovered.value = event.payload.files;
    currentStatus.value = `Temps restant : ${event.payload.eta}`;
  });

  await listen('photorec-done', () => {
    scanProgress.value = 100;
    currentStatus.value = "Opération terminée avec succès.";
  });
});
</script>

<style>
/* Une petite animation custom pour l'apparition fluide du panneau avancé */
@keyframes fadeIn {
  from { opacity: 0; transform: translateY(-5px); }
  to { opacity: 1; transform: translateY(0); }
}
.animate-fade-in {
  animation: fadeIn 0.3s ease-out forwards;
}

/* Couleurs spécifiques très sombres pour les inputs en dark mode */
.dark .dark\:bg-gray-750 { background-color: #2d3748; }
</style>