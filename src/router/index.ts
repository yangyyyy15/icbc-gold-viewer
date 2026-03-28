import { createRouter, createWebHashHistory } from 'vue-router';
import GoldHomeView from '../views/GoldHomeView.vue';

const router = createRouter({
  history: createWebHashHistory(),
  routes: [
    {
      path: '/',
      name: 'home',
      component: GoldHomeView,
    },
  ],
});

export default router;