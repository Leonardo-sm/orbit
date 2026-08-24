import { createFileRoute } from '@tanstack/react-router';
import { JiraPage } from '@/pages/jira/jira-page';

export const Route = createFileRoute('/jira')({ component: JiraPage });
