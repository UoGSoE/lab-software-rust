import { Badge, Button, Callout, Card, Heading, Separator, Text } from '@fluxui-dev/react';
import { CheckIcon, TrashIcon } from '@fluxui-dev/react/icons';
import { Head, router } from '@inertiajs/react';

import AppLayout, { formatDate } from '@/layouts/AppLayout';

interface Mark {
    id: number;
    place: string;
    version: string | null;
    removedBy: string | null;
    removedAt: string | null;
}

interface Package {
    name: string;
    marked: Mark[];
    stillUsedBy: string[];
}

interface Props {
    academicSession: string;
    isPastYear: boolean;
    canEdit: boolean;
    packages: Package[];
}

export default function Index({ academicSession, isPastYear, canEdit, packages }: Props) {
    return (
        <AppLayout>
            <Head title="Removals" />

            <Heading size="xl" level={1}>
                Software marked for removal
            </Heading>
            <Text>Session {academicSession}</Text>

            <Text className="mt-4">
                Each package someone has marked for removal, and who still uses it. Once you've dealt with a package on
                the lab images, record what you decided so it isn't copied into next year.
            </Text>

            {isPastYear && (
                <Callout
                    className="mt-6"
                    variant="warning"
                    heading={`You're looking at ${academicSession}`}
                    text="Past academic years can't be changed."
                />
            )}

            <Separator className="mt-6" />

            {packages.length === 0 && <Text className="mt-6">Nothing is marked for removal.</Text>}

            {packages.map((software) => (
                <Card key={software.name} className="mt-6 space-y-4">
                    <div className="flex flex-col justify-between gap-2 md:flex-row md:items-start">
                        <Heading size="lg" level={2}>
                            {software.name}
                        </Heading>
                        {software.stillUsedBy.length === 0 ? (
                            <Badge color="green">Nobody else uses it</Badge>
                        ) : (
                            <Badge color="amber">Still used by {software.stillUsedBy.length}</Badge>
                        )}
                    </div>

                    <div>
                        <Text variant="strong">Marked for removal by</Text>
                        <ul className="mt-1 space-y-1">
                            {software.marked.map((mark) => (
                                <li key={mark.id}>
                                    <Text>
                                        {mark.place}
                                        {mark.version && `, version ${mark.version}`}
                                        {mark.removedBy && ` (${mark.removedBy}`}
                                        {mark.removedBy &&
                                            mark.removedAt &&
                                            `, ${formatDate(mark.removedAt.slice(0, 10))}`}
                                        {mark.removedBy && ')'}
                                    </Text>
                                </li>
                            ))}
                        </ul>
                    </div>

                    {software.stillUsedBy.length > 0 && (
                        <div>
                            <Text variant="strong">Still used by</Text>
                            <Text className="mt-1">{software.stillUsedBy.join(', ')}</Text>
                        </div>
                    )}

                    {canEdit && (
                        <div className="flex flex-col gap-2 md:flex-row md:justify-end">
                            <Button
                                icon={CheckIcon}
                                size="sm"
                                onClick={() =>
                                    decide('kept', software.name, `Keep ${software.name} on the lab images?`)
                                }
                            >
                                Kept on the images
                            </Button>
                            <Button
                                icon={TrashIcon}
                                size="sm"
                                variant="danger"
                                onClick={() =>
                                    decide(
                                        'removed',
                                        software.name,
                                        `Has ${software.name} been taken off the lab images? Its marked entries will be deleted.`,
                                    )
                                }
                            >
                                Removed from the images
                            </Button>
                        </div>
                    )}
                </Card>
            ))}
        </AppLayout>
    );
}

function decide(decision: 'kept' | 'removed', name: string, question: string) {
    if (window.confirm(question)) {
        router.post(`/removals/${decision}`, { name }, { preserveScroll: true });
    }
}
