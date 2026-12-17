import { Badge, Button, Card, Heading, Input, Modal, modal, Separator, Text } from '@fluxui-dev/react';
import { PencilSquareIcon, PlusIcon, TrashIcon } from '@fluxui-dev/react/icons';
import { Form, Head } from '@inertiajs/react';

import AppLayout from '@/layouts/AppLayout';

interface School {
    id: number;
    name: string;
    course_prefix: string;
}

interface AcademicSession {
    id: number;
    name: string;
    is_default: boolean;
}

interface Props {
    requestPeriod: {
        requests_open_on: string | null;
        requests_close_on: string | null;
        reminder_days: number;
    };
    schools: School[];
    academicSessions: AcademicSession[];
}

export default function Settings({ requestPeriod, schools, academicSessions }: Props) {
    return (
        <AppLayout>
            <Head title="Settings" />

            <Heading size="xl" level={1}>
                Settings
            </Heading>

            <Separator className="my-6" />

            <div className="grid items-start gap-6 lg:grid-cols-3">
                <Card>
                    <Form
                        action="/settings/request-period"
                        method="put"
                        options={{ preserveScroll: true }}
                        className="space-y-6"
                    >
                        {({ processing }) => (
                            <>
                                <Heading size="lg" level={2}>
                                    Software request period
                                </Heading>
                                <Input
                                    type="date"
                                    name="requests_open_on"
                                    label="Staff can sign off and request software from"
                                    defaultValue={requestPeriod.requests_open_on ?? ''}
                                />
                                <Input
                                    type="date"
                                    name="requests_close_on"
                                    label="Until the end of"
                                    defaultValue={requestPeriod.requests_close_on ?? ''}
                                />

                                <Separator />

                                <Input
                                    type="number"
                                    name="reminder_days"
                                    label="Days before those dates to send reminders"
                                    min={0}
                                    defaultValue={String(requestPeriod.reminder_days)}
                                />

                                <Button type="submit" variant="primary" loading={processing}>
                                    Save
                                </Button>
                            </>
                        )}
                    </Form>
                </Card>

                <Card className="space-y-6">
                    <div className="flex items-center justify-between">
                        <Heading size="lg" level={2}>
                            Schools
                        </Heading>
                        <Button
                            icon={PlusIcon}
                            size="sm"
                            tooltip="Add a school"
                            onClick={() => modal('school').open({})}
                        />
                    </div>

                    <ul className="space-y-2">
                        {schools.map((school) => (
                            <li key={school.id} className="flex items-center justify-between gap-2">
                                <Text>
                                    {school.name} <Badge size="sm">{school.course_prefix}</Badge>
                                </Text>
                                <span className="flex">
                                    <Button
                                        icon={PencilSquareIcon}
                                        size="sm"
                                        variant="ghost"
                                        tooltip={`Change ${school.name}`}
                                        onClick={() => modal('school').open({ school })}
                                    />
                                    <Button
                                        icon={TrashIcon}
                                        size="sm"
                                        variant="ghost"
                                        tooltip={`Remove ${school.name}`}
                                        onClick={() => modal('remove-school').open(school)}
                                    />
                                </span>
                            </li>
                        ))}
                    </ul>
                </Card>

                <Card className="space-y-6">
                    <div className="flex items-center justify-between">
                        <Heading size="lg" level={2}>
                            Academic sessions
                        </Heading>
                        <Button
                            icon={PlusIcon}
                            size="sm"
                            tooltip="Start a new academic year"
                            onClick={() => modal('new-academic-year').open()}
                        />
                    </div>

                    <ul className="space-y-2">
                        {academicSessions.map((academicSession) => (
                            <li key={academicSession.id} className="flex min-h-8 items-center justify-between gap-2">
                                <Text>{academicSession.name}</Text>
                                {academicSession.is_default && <Badge color="sky">Current</Badge>}
                            </li>
                        ))}
                    </ul>
                </Card>
            </div>

            <SchoolModal />
            <RemoveSchoolModal />
            <NewAcademicYearModal current={academicSessions.find((academicSession) => academicSession.is_default)} />
        </AppLayout>
    );
}

function SchoolModal() {
    return (
        <Modal<{ school?: School }> name="school" flyout className="md:w-120">
            {({ payload }) => {
                const school = payload?.school;

                return (
                    <Form
                        action={school ? `/schools/${school.id}` : '/schools'}
                        method={school ? 'put' : 'post'}
                        options={{ preserveScroll: true, preserveState: true }}
                        onSuccess={() => modal('school').close()}
                        className="space-y-6"
                    >
                        {({ processing }) => (
                            <>
                                <Heading size="lg">{school ? `Change ${school.name}` : 'Add a school'}</Heading>
                                <Input name="name" label="School name" defaultValue={school?.name} autoFocus />
                                <Input
                                    name="course_prefix"
                                    label="Course prefix"
                                    descriptionTrailing="The letters its course codes start with, like ENG or MATH."
                                    defaultValue={school?.course_prefix}
                                />
                                <div className="flex justify-end gap-2">
                                    <Modal.Close>
                                        <Button type="button" variant="ghost">
                                            Cancel
                                        </Button>
                                    </Modal.Close>
                                    <Button type="submit" variant="primary" loading={processing}>
                                        {school ? 'Save changes' : 'Add school'}
                                    </Button>
                                </div>
                            </>
                        )}
                    </Form>
                );
            }}
        </Modal>
    );
}

/** "2026-2027" becomes "2027-2028". */
function yearAfter(name: string | undefined): string {
    const [first, second] = (name ?? '').split('-').map(Number);

    return first && second ? `${first + 1}-${second + 1}` : '';
}

function NewAcademicYearModal({ current }: { current?: AcademicSession }) {
    return (
        <Modal name="new-academic-year" className="md:w-120">
            <Form
                action="/academic-sessions"
                method="post"
                options={{ preserveScroll: true, preserveState: true }}
                onSuccess={() => modal('new-academic-year').close()}
                className="space-y-6"
            >
                {({ processing }) => (
                    <>
                        <div>
                            <Heading size="lg">Start a new academic year</Heading>
                            <Text>
                                The courses and software from {current?.name} are copied into the new year, which
                                becomes the current year for everyone. Sign-offs start again from scratch.
                            </Text>
                        </div>
                        <Input name="name" label="Academic year" defaultValue={yearAfter(current?.name)} />
                        <div className="flex justify-end gap-2">
                            <Modal.Close>
                                <Button type="button" variant="ghost">
                                    Cancel
                                </Button>
                            </Modal.Close>
                            <Button type="submit" variant="primary" loading={processing}>
                                Start the new year
                            </Button>
                        </div>
                    </>
                )}
            </Form>
        </Modal>
    );
}

function RemoveSchoolModal() {
    return (
        <Modal<School> name="remove-school">
            {({ payload: school }) =>
                school && (
                    <div className="space-y-6">
                        <div>
                            <Heading size="lg">Remove {school.name}?</Heading>
                            <Text>Its courses and software stay as they are. You can add the school back later.</Text>
                        </div>
                        <div className="flex justify-end gap-2">
                            <Modal.Close>
                                <Button type="button" variant="ghost">
                                    Cancel
                                </Button>
                            </Modal.Close>
                            <Button
                                href={`/schools/${school.id}`}
                                method="delete"
                                preserveScroll
                                variant="danger"
                                onSuccess={() => modal('remove-school').close()}
                            >
                                Remove school
                            </Button>
                        </div>
                    </div>
                )
            }
        </Modal>
    );
}
